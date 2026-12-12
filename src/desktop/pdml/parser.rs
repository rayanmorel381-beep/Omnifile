//! PDML (Packet Details Markup Language) parser implementation.
//!
//! Parses the XML export format produced by packet analyzers such as
//! Wireshark (`tshark -T pdml`) into a structured [`PdmlDocument`] of
//! packets, protos and fields. The byte-level scanning is delegated to the
//! shared XML cursor.

use super::error::{PdmlError, PdmlErrorKind};
use super::value::{PdmlDocument, PdmlNode, PdmlPacket};
use crate::desktop::xml::error::{XmlError, XmlErrorKind};
use crate::desktop::xml::lexer::Cursor;

/// Resource limits used to bound PDML parsing on large or untrusted input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PdmlLimits {
    /// Maximum nesting depth allowed for packet element trees.
    pub max_depth: usize,
    /// Maximum total number of nodes allowed in the document.
    pub max_node_count: usize,
    /// Maximum number of attributes allowed on a single element.
    pub max_attribute_count: usize,
    /// Maximum length allowed for a single attribute value.
    pub max_attribute_value_len: usize,
}

/// Conservative default limits for PDML parsing and validation.
pub const DEFAULT_PDML_LIMITS: PdmlLimits = PdmlLimits {
    max_depth: 128,
    max_node_count: 16 * 1024 * 1024,
    max_attribute_count: 256,
    max_attribute_value_len: 16 * 1024 * 1024,
};

/// Stateful PDML parser configured through [`PdmlLimits`].
pub struct PdmlParser<'a> {
    cursor: Cursor<'a>,
    limits: PdmlLimits,
    nodes_seen: usize,
}

impl<'a> PdmlParser<'a> {
    /// Creates a parser with [`DEFAULT_PDML_LIMITS`].
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self {
            cursor: Cursor::new(bytes),
            limits: DEFAULT_PDML_LIMITS,
            nodes_seen: 0,
        }
    }

    /// Replaces the full parser limit set.
    pub const fn limits(mut self, limits: PdmlLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Overrides only the maximum element nesting depth.
    pub const fn max_depth(mut self, max_depth: usize) -> Self {
        self.limits.max_depth = max_depth;
        self
    }

    /// Overrides only the maximum number of parsed nodes.
    pub const fn max_node_count(mut self, max_node_count: usize) -> Self {
        self.limits.max_node_count = max_node_count;
        self
    }

    /// Parses the PDML document into a structured [`PdmlDocument`].
    pub fn parse(mut self) -> Result<PdmlDocument<'a>, PdmlError> {
        self.skip_preamble()?;
        let document = self.parse_document()?;
        self.skip_trailing()?;
        Ok(document)
    }

    /// Validates PDML structure without retaining the parsed tree.
    pub fn validate(self) -> Result<(), PdmlError> {
        self.parse().map(|_| ())
    }

    fn tick_node(&mut self) -> Result<(), PdmlError> {
        self.nodes_seen = self.nodes_seen.saturating_add(1);
        if self.nodes_seen > self.limits.max_node_count {
            return Err(self.err(PdmlErrorKind::MaxNodeCountExceeded));
        }
        Ok(())
    }

    fn skip_preamble(&mut self) -> Result<(), PdmlError> {
        self.cursor.skip_whitespace();
        loop {
            if self.cursor.starts_with(b"<?") {
                self.skip_processing_instruction()?;
            } else if self.cursor.starts_with(b"<!DOCTYPE") {
                self.skip_doctype()?;
            } else if self.cursor.starts_with(b"<!--") {
                self.parse_comment()?;
            } else {
                break;
            }
            self.cursor.skip_whitespace();
        }
        Ok(())
    }

    fn skip_trailing(&mut self) -> Result<(), PdmlError> {
        self.cursor.skip_whitespace();
        while self.cursor.starts_with(b"<!--") {
            self.parse_comment()?;
            self.cursor.skip_whitespace();
        }
        if !self.cursor.is_eof() {
            return Err(self.err(PdmlErrorKind::UnexpectedToken));
        }
        Ok(())
    }

    fn parse_document(&mut self) -> Result<PdmlDocument<'a>, PdmlError> {
        self.cursor.skip_whitespace();
        if self.cursor.is_eof() {
            return Err(self.err(PdmlErrorKind::Eof));
        }
        let start = self.cursor.position();
        self.cursor.expect(b'<').map_err(from_xml)?;
        let tag = self.cursor.read_name().map_err(from_xml)?;
        if tag != "pdml" {
            return Err(PdmlError::new(PdmlErrorKind::UnsupportedRoot, start));
        }

        let mut creator = None;
        let mut version = None;
        let mut time = None;
        let mut capture_file = None;
        for (key, value) in self.parse_attributes()? {
            match key {
                "creator" => creator = Some(value),
                "version" => version = Some(value),
                "time" => time = Some(value),
                "capture_file" => capture_file = Some(value),
                _ => {}
            }
        }

        self.cursor.skip_whitespace();
        if self.cursor.starts_with(b"/>") {
            self.cursor.advance(2);
            return Ok(PdmlDocument {
                creator,
                version,
                time,
                capture_file,
                packets: Vec::new(),
            });
        }
        self.cursor.expect(b'>').map_err(from_xml)?;

        let children = self.parse_children(0)?;

        if !self.cursor.starts_with(b"</") {
            return Err(PdmlError::new(PdmlErrorKind::UnterminatedTag, start));
        }
        self.cursor.advance(2);
        self.cursor.skip_whitespace();
        let closing = self.cursor.read_name().map_err(from_xml)?;
        if closing != tag {
            return Err(self.err(PdmlErrorKind::MismatchedClosingTag));
        }
        self.cursor.skip_whitespace();
        self.cursor.expect(b'>').map_err(from_xml)?;

        let packets = children
            .into_iter()
            .filter(|node| node.tag == "packet")
            .map(|node| PdmlPacket {
                nodes: node.children,
            })
            .collect();

        Ok(PdmlDocument {
            creator,
            version,
            time,
            capture_file,
            packets,
        })
    }

    fn parse_children(&mut self, depth: usize) -> Result<Vec<PdmlNode<'a>>, PdmlError> {
        let mut children = Vec::new();
        loop {
            self.cursor.skip_whitespace();
            if self.cursor.is_eof() {
                break;
            }
            if self.cursor.peek() != Some(b'<') {
                let text = self.cursor.read_text_until_lt().map_err(from_xml)?;
                if !text.trim().is_empty() {
                    self.tick_node()?;
                    children.push(PdmlNode {
                        tag: "#text",
                        name: None,
                        showname: None,
                        show: None,
                        value: None,
                        pos: None,
                        size: None,
                        hide: None,
                        text: Some(text),
                        children: Vec::new(),
                    });
                }
                continue;
            }
            match self.cursor.peek_at(1) {
                Some(b'/') => break,
                Some(b'!') => {
                    if self.cursor.starts_with(b"<!--") {
                        self.parse_comment()?;
                    } else if self.cursor.starts_with(b"<![CDATA[") {
                        self.parse_cdata()?;
                    } else {
                        self.skip_declaration()?;
                    }
                }
                Some(b'?') => self.skip_processing_instruction()?,
                None => break,
                _ => {
                    if depth >= self.limits.max_depth {
                        return Err(self.err(PdmlErrorKind::MaxDepthExceeded));
                    }
                    children.push(self.parse_element(depth)?);
                }
            }
        }
        Ok(children)
    }

    fn parse_element(&mut self, depth: usize) -> Result<PdmlNode<'a>, PdmlError> {
        self.tick_node()?;
        let start = self.cursor.position();
        self.cursor.expect(b'<').map_err(from_xml)?;
        let tag = self.cursor.read_name().map_err(from_xml)?;

        let mut node = PdmlNode {
            tag,
            name: None,
            showname: None,
            show: None,
            value: None,
            pos: None,
            size: None,
            hide: None,
            text: None,
            children: Vec::new(),
        };
        for (key, value) in self.parse_attributes()? {
            match key {
                "name" => node.name = Some(value),
                "showname" => node.showname = Some(value),
                "show" => node.show = Some(value),
                "value" => node.value = Some(value),
                "pos" => node.pos = Some(value),
                "size" => node.size = Some(value),
                "hide" => node.hide = Some(value),
                _ => {}
            }
        }

        self.cursor.skip_whitespace();
        if self.cursor.starts_with(b"/>") {
            self.cursor.advance(2);
            return Ok(node);
        }
        self.cursor.expect(b'>').map_err(from_xml)?;

        loop {
            let content = self.cursor.read_text_until_lt().map_err(from_xml)?;
            if !content.trim().is_empty() && node.text.is_none() {
                node.text = Some(content.trim());
                self.tick_node()?;
            }
            if self.cursor.is_eof() {
                return Err(PdmlError::new(PdmlErrorKind::UnterminatedTag, start));
            }
            match self.cursor.peek_at(1) {
                Some(b'/') => {
                    self.cursor.advance(2);
                    self.cursor.skip_whitespace();
                    let closing = self.cursor.read_name().map_err(from_xml)?;
                    if closing != tag {
                        return Err(self.err(PdmlErrorKind::MismatchedClosingTag));
                    }
                    self.cursor.skip_whitespace();
                    self.cursor.expect(b'>').map_err(from_xml)?;
                    break;
                }
                Some(b'!') => {
                    if self.cursor.starts_with(b"<!--") {
                        self.parse_comment()?;
                    } else if self.cursor.starts_with(b"<![CDATA[") {
                        self.parse_cdata()?;
                    } else {
                        self.skip_declaration()?;
                    }
                }
                Some(b'?') => self.skip_processing_instruction()?,
                None => {
                    return Err(PdmlError::new(PdmlErrorKind::UnterminatedTag, start));
                }
                _ => {
                    if depth + 1 >= self.limits.max_depth {
                        return Err(self.err(PdmlErrorKind::MaxDepthExceeded));
                    }
                    node.children.push(self.parse_element(depth + 1)?);
                }
            }
        }
        Ok(node)
    }

    fn parse_attributes(&mut self) -> Result<Vec<(&'a str, &'a str)>, PdmlError> {
        let mut attrs = Vec::new();
        let mut count = 0usize;
        loop {
            self.cursor.skip_whitespace();
            match self.cursor.peek() {
                Some(b'>') | Some(b'/') | None => break,
                _ => {}
            }
            let name = self.cursor.read_name().map_err(from_xml)?;
            self.cursor.skip_whitespace();
            self.cursor.expect(b'=').map_err(from_xml)?;
            self.cursor.skip_whitespace();
            let value = self.cursor.read_attr_value().map_err(from_xml)?;
            if value.len() > self.limits.max_attribute_value_len {
                return Err(self.err(PdmlErrorKind::MaxAttributeValueLengthExceeded));
            }
            count = count.saturating_add(1);
            if count > self.limits.max_attribute_count {
                return Err(self.err(PdmlErrorKind::MaxAttributeCountExceeded));
            }
            attrs.push((name, value));
        }
        Ok(attrs)
    }

    fn parse_comment(&mut self) -> Result<(), PdmlError> {
        let start = self.cursor.position();
        self.cursor.expect_str(b"<!--").map_err(from_xml)?;
        self.tick_node()?;
        loop {
            if self.cursor.is_eof() {
                return Err(PdmlError::new(PdmlErrorKind::UnterminatedComment, start));
            }
            if self.cursor.starts_with(b"-->") {
                self.cursor.advance(3);
                return Ok(());
            }
            self.cursor.advance(1);
        }
    }

    fn parse_cdata(&mut self) -> Result<(), PdmlError> {
        let start = self.cursor.position();
        self.cursor.expect_str(b"<![CDATA[").map_err(from_xml)?;
        self.tick_node()?;
        loop {
            if self.cursor.is_eof() {
                return Err(PdmlError::new(PdmlErrorKind::UnterminatedCdata, start));
            }
            if self.cursor.starts_with(b"]]>") {
                self.cursor.advance(3);
                return Ok(());
            }
            self.cursor.advance(1);
        }
    }

    fn skip_processing_instruction(&mut self) -> Result<(), PdmlError> {
        let start = self.cursor.position();
        self.cursor.advance(2);
        loop {
            if self.cursor.is_eof() {
                return Err(PdmlError::new(
                    PdmlErrorKind::UnterminatedProcessingInstruction,
                    start,
                ));
            }
            if self.cursor.starts_with(b"?>") {
                self.cursor.advance(2);
                return Ok(());
            }
            self.cursor.advance(1);
        }
    }

    fn skip_declaration(&mut self) -> Result<(), PdmlError> {
        self.cursor.advance(2);
        while !matches!(self.cursor.peek(), Some(b'>') | None) {
            self.cursor.advance(1);
        }
        self.cursor.try_consume(b'>');
        Ok(())
    }

    fn skip_doctype(&mut self) -> Result<(), PdmlError> {
        let start = self.cursor.position();
        self.cursor.advance(2);
        let mut depth = 1usize;
        loop {
            match self.cursor.peek() {
                None => {
                    return Err(PdmlError::new(PdmlErrorKind::UnterminatedTag, start));
                }
                Some(b'<') => {
                    depth = depth.saturating_add(1);
                    self.cursor.advance(1);
                }
                Some(b'>') => {
                    self.cursor.advance(1);
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Ok(());
                    }
                }
                Some(_) => self.cursor.advance(1),
            }
        }
    }

    fn err(&self, kind: PdmlErrorKind) -> PdmlError {
        PdmlError::new(kind, self.cursor.position())
    }
}

fn from_xml(error: XmlError) -> PdmlError {
    let kind = match error.kind {
        XmlErrorKind::InvalidUtf8 => PdmlErrorKind::InvalidUtf8,
        XmlErrorKind::Eof => PdmlErrorKind::Eof,
        XmlErrorKind::UnexpectedToken => PdmlErrorKind::UnexpectedToken,
        XmlErrorKind::InvalidTagName => PdmlErrorKind::InvalidTagName,
        XmlErrorKind::UnterminatedTag => PdmlErrorKind::UnterminatedTag,
        XmlErrorKind::UnterminatedComment => PdmlErrorKind::UnterminatedComment,
        XmlErrorKind::UnterminatedCdata => PdmlErrorKind::UnterminatedCdata,
        XmlErrorKind::UnterminatedProcessingInstruction => {
            PdmlErrorKind::UnterminatedProcessingInstruction
        }
        XmlErrorKind::UnterminatedAttributeValue => PdmlErrorKind::UnterminatedAttributeValue,
        XmlErrorKind::MismatchedClosingTag => PdmlErrorKind::MismatchedClosingTag,
        XmlErrorKind::DuplicateAttribute => PdmlErrorKind::DuplicateAttribute,
        XmlErrorKind::InvalidEntity => PdmlErrorKind::InvalidEntity,
        XmlErrorKind::InvalidDeclaration => PdmlErrorKind::InvalidDeclaration,
        XmlErrorKind::MaxDepthExceeded => PdmlErrorKind::MaxDepthExceeded,
        XmlErrorKind::MaxNodeCountExceeded => PdmlErrorKind::MaxNodeCountExceeded,
        XmlErrorKind::MaxAttributeCountExceeded => PdmlErrorKind::MaxAttributeCountExceeded,
        XmlErrorKind::MaxAttributeValueLengthExceeded => {
            PdmlErrorKind::MaxAttributeValueLengthExceeded
        }
        XmlErrorKind::IoError => PdmlErrorKind::IoError,
    };
    PdmlError::new(kind, error.offset)
}

/// Parses PDML input using [`DEFAULT_PDML_LIMITS`].
pub fn parse_pdml(bytes: &[u8]) -> Result<PdmlDocument<'_>, PdmlError> {
    PdmlParser::new(bytes).parse()
}

/// Performs fast PDML validation without keeping the parsed node tree.
pub fn validate_pdml(bytes: &[u8]) -> Result<(), PdmlError> {
    PdmlParser::new(bytes).validate()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<pdml version="0" creator="wireshark/4.2.0" time="Thu Jan  1 00:00:00 2024" capture_file="traffic.pcapng">
  <packet>
    <proto name="geninfo" showname="General information" size="72" pos="0">
      <field name="num" showname="Number" show="1" value="1"/>
    </proto>
    <proto name="frame" showname="Frame 1: 72 bytes on wire (576 bits), 72 bytes captured" size="72" pos="0">
      <field name="frame.number" showname="Frame Number" show="1" value="1"/>
      <field name="frame.len" showname="Frame Length" show="72" value="48" size="4"/>
    </proto>
    <proto name="eth" showname="Ethernet II" size="14" pos="0">
      <field name="eth.dst" showname="Destination" show="00:11:22:33:44:55" value="001122334455" size="6"/>
      <field name="eth.src" showname="Source" show="aa:bb:cc:dd:ee:ff" value="aabbccddeeff" size="6"/>
    </proto>
    <proto name="ip" showname="Internet Protocol Version 4" size="20" pos="14">
      <field name="ip.src" showname="Source Address" show="192.168.1.10" value="c0a8010a"/>
      <field name="ip.dst" showname="Destination Address" show="192.168.1.1" value="c0a80101"/>
    </proto>
  </packet>
  <packet>
    <proto name="geninfo" showname="General information" size="54" pos="0">
      <field name="num" showname="Number" show="2" value="2"/>
    </proto>
  </packet>
</pdml>
"#;

    #[test]
    fn parses_document_metadata_and_packets() {
        let doc = parse_pdml(SAMPLE.as_bytes()).unwrap();
        assert_eq!(doc.creator(), Some("wireshark/4.2.0"));
        assert_eq!(doc.version(), Some("0"));
        assert_eq!(doc.capture_file(), Some("traffic.pcapng"));
        assert_eq!(doc.packets().len(), 2);

        let packet = &doc.packets()[0];
        let frame = packet.find("frame").expect("frame proto");
        assert!(frame.is_proto());
        assert_eq!(
            frame.showname().unwrap(),
            "Frame 1: 72 bytes on wire (576 bits), 72 bytes captured"
        );
        assert_eq!(frame.pos(), Some("0"));
        assert_eq!(frame.pos_u64(), Some(0));
    }

    #[test]
    fn navigates_nested_fields() {
        let doc = parse_pdml(SAMPLE.as_bytes()).unwrap();
        let eth = doc.packets()[0].find("eth").expect("eth proto");
        let src = eth.child("eth.src").expect("eth.src field");
        assert!(src.is_field());
        assert_eq!(src.show(), Some("aa:bb:cc:dd:ee:ff"));
        assert_eq!(
            src.raw_bytes().unwrap(),
            vec![0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]
        );
        assert_eq!(src.size_u64(), Some(6));
    }

    #[test]
    fn decodes_raw_bytes_from_hex_value() {
        let doc = parse_pdml(SAMPLE.as_bytes()).unwrap();
        let ip = doc.packets()[0].find("ip").expect("ip proto");
        let dst = ip.child("ip.dst").expect("ip.dst field");
        assert_eq!(dst.raw_bytes().unwrap(), vec![0xc0, 0xa8, 0x01, 0x01]);
        let src = ip.child("ip.src").expect("ip.src field");
        assert!(!src.hidden());
        assert_eq!(ip.pos_u64(), Some(14));
    }

    #[test]
    fn keeps_literal_text_between_fields() {
        let input = r#"<pdml><packet><proto name="frame">raw text between
      <field name="frame.number" value="1"/></proto></packet></pdml>"#;
        let doc = parse_pdml(input.as_bytes()).unwrap();
        let frame = doc.packets()[0].find("frame").unwrap();
        assert_eq!(frame.text(), Some("raw text between"));
        assert_eq!(
            frame.child("frame.number").and_then(|n| n.value()),
            Some("1")
        );
    }

    #[test]
    fn honours_hidden_marker() {
        let input = r#"<pdml><packet><proto name="frame"><field name="frame.time" showname="Arrival Time" hide="yes" show="Thu Jan 1 00:00:00"/></proto></packet></pdml>"#;
        let doc = parse_pdml(input.as_bytes()).unwrap();
        let time = doc.packets()[0]
            .find("frame")
            .unwrap()
            .child("frame.time")
            .unwrap();
        assert!(time.hidden());
        assert_eq!(time.show(), Some("Thu Jan 1 00:00:00"));
    }

    #[test]
    fn validate_accepts_well_formed_document() {
        validate_pdml(SAMPLE.as_bytes()).unwrap();
    }

    #[test]
    fn rejects_wrong_root_element() {
        let err = parse_pdml(b"<xml><packet/></xml>").unwrap_err();
        assert_eq!(err.kind, PdmlErrorKind::UnsupportedRoot);
    }

    #[test]
    fn rejects_mismatched_closing_tag() {
        let err = parse_pdml(br#"<pdml><packet></proto></pdml>"#).unwrap_err();
        assert_eq!(err.kind, PdmlErrorKind::MismatchedClosingTag);
    }

    #[test]
    fn rejects_unterminated_document() {
        let err = parse_pdml(br#"<pdml><packet>"#).unwrap_err();
        assert_eq!(err.kind, PdmlErrorKind::UnterminatedTag);
    }

    #[test]
    fn rejects_empty_input() {
        let err = parse_pdml(b"").unwrap_err();
        assert_eq!(err.kind, PdmlErrorKind::Eof);
    }

    #[test]
    fn enforces_node_count_limit() {
        let err = PdmlParser::new(SAMPLE.as_bytes())
            .max_node_count(0)
            .parse()
            .unwrap_err();
        assert_eq!(err.kind, PdmlErrorKind::MaxNodeCountExceeded);
    }

    #[test]
    fn enforces_depth_limit() {
        let err = PdmlParser::new(br#"<pdml><packet><proto><field><field><field><field/></field></field></field></proto></packet></pdml>"#)
            .max_depth(2)
            .parse()
            .unwrap_err();
        assert_eq!(err.kind, PdmlErrorKind::MaxDepthExceeded);
    }

    #[test]
    fn enforces_attribute_value_length_limit() {
        let long = format!(r#"<pdml creator="{}"><packet/></pdml>"#, "x".repeat(4096));
        let err = PdmlParser::new(long.as_bytes())
            .limits(PdmlLimits {
                max_attribute_value_len: 16,
                ..DEFAULT_PDML_LIMITS
            })
            .parse()
            .unwrap_err();
        assert_eq!(err.kind, PdmlErrorKind::MaxAttributeValueLengthExceeded);
    }
}

use crate::api::{ConvertError, Format, OmniValue};
use crate::core::omni::parser::parse_error_with_context;

pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError> {
    validate_pdml(input).map_err(|error| {
        parse_error_with_context(
            Format::Pdml,
            input,
            error.offset,
            format!("{:?}", error.kind),
        )
    })
}

pub(crate) fn parse(input: &[u8]) -> Result<OmniValue, ConvertError> {
    validate(input)?;
    crate::core::omni::parser::parse_bytes(Format::Xml, input)
}

pub(crate) fn describe(input: &[u8]) -> Result<Vec<String>, ConvertError> {
    validate(input)?;
    Ok(vec![Format::Pdml.as_str().to_owned()])
}

pub(crate) fn write(value: &OmniValue) -> Result<String, ConvertError> {
    let output = crate::core::omni::parser::render(Format::Xml, value)?;
    validate(output.as_bytes())?;
    Ok(output)
}
