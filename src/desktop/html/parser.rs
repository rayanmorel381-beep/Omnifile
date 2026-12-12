//! HTML parser implementation, depth checks, and strict validation helpers.

use super::entity::validate_entity;
use super::error::{HtmlError, HtmlErrorKind};
use super::lexer::Cursor;
use super::value::HtmlValue;

const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

const RAW_TEXT_ELEMENTS: &[&str] = &["script", "style"];

/// Default maximum nesting depth accepted by the HTML parser.
pub const DEFAULT_MAX_HTML_DEPTH: usize = 2048;

/// Resource limits used to bound HTML parsing on large or adversarial input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HtmlLimits {
    /// Maximum element nesting depth accepted during parsing.
    pub max_depth: usize,
    /// Maximum total number of nodes accepted in the document.
    pub max_node_count: usize,
    /// Maximum number of attributes allowed on a single element.
    pub max_attribute_count: usize,
    /// Maximum length allowed for a single attribute value.
    pub max_attribute_value_len: usize,
}

/// Conservative default limits for HTML parsing and validation.
pub const DEFAULT_HTML_LIMITS: HtmlLimits = HtmlLimits {
    max_depth: DEFAULT_MAX_HTML_DEPTH,
    max_node_count: 4 * 1024 * 1024,
    max_attribute_count: 4096,
    max_attribute_value_len: 8 * 1024 * 1024,
};

/// Stateful HTML parser configured through [`HtmlLimits`].
pub struct HtmlParser<'a> {
    cursor: Cursor<'a>,
    limits: HtmlLimits,
    nodes_seen: usize,
}

impl<'a> HtmlParser<'a> {
    /// Creates a parser with [`DEFAULT_HTML_LIMITS`].
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self {
            cursor: Cursor::new(bytes),
            limits: DEFAULT_HTML_LIMITS,
            nodes_seen: 0,
        }
    }

    /// Replaces the full parser limit set.
    pub const fn limits(mut self, limits: HtmlLimits) -> Self {
        self.limits = limits;
        self
    }

    pub const fn with_limits(self, limits: HtmlLimits) -> Self {
        self.limits(limits)
    }

    pub const fn with_max_depth(self, max_depth: usize) -> Self {
        self.max_depth(max_depth)
    }

    /// Overrides only the maximum nesting depth.
    pub const fn max_depth(mut self, max_depth: usize) -> Self {
        self.limits.max_depth = max_depth;
        self
    }

    /// Parses the document and returns a top-level [`HtmlValue`].
    pub fn parse(mut self) -> Result<HtmlValue<'a>, HtmlError> {
        self.parse_nodes(0)?;
        Ok(HtmlValue::Document)
    }

    /// Validates the document without retaining a DOM-like structure.
    pub fn validate(mut self) -> Result<(), HtmlError> {
        self.parse_nodes(0)?;
        Ok(())
    }

    fn tick_node(&mut self) -> Result<(), HtmlError> {
        self.nodes_seen = self.nodes_seen.saturating_add(1);
        if self.nodes_seen > self.limits.max_node_count {
            return Err(HtmlError::new(
                HtmlErrorKind::MaxNodeCountExceeded,
                self.cursor.position(),
            ));
        }
        Ok(())
    }

    fn parse_nodes(&mut self, depth: usize) -> Result<(), HtmlError> {
        if depth > self.limits.max_depth {
            return Err(HtmlError::new(
                HtmlErrorKind::MaxDepthExceeded,
                self.cursor.position(),
            ));
        }

        while !self.cursor.is_eof() {
            if self.cursor.peek() == Some(b'<') {
                if self.cursor.starts_with(b"</") {
                    return Ok(());
                }
                if self.cursor.starts_with(b"<!--") {
                    self.parse_comment()?;
                } else if self.cursor.starts_with(b"<!") {
                    self.parse_doctype()?;
                } else {
                    self.parse_element(depth)?;
                }
            } else {
                self.parse_text()?;
            }
        }

        Ok(())
    }

    fn parse_comment(&mut self) -> Result<(), HtmlError> {
        self.tick_node()?;
        let start = self.cursor.position();
        self.cursor.advance(4);

        loop {
            if self.cursor.is_eof() {
                return Err(HtmlError::new(HtmlErrorKind::UnterminatedComment, start));
            }
            if self.cursor.starts_with(b"-->") {
                self.cursor.advance(3);
                return Ok(());
            }
            self.cursor.advance(1);
        }
    }

    fn parse_doctype(&mut self) -> Result<(), HtmlError> {
        self.tick_node()?;
        let start = self.cursor.position();
        self.cursor.advance(2);

        loop {
            if self.cursor.is_eof() {
                return Err(HtmlError::new(HtmlErrorKind::UnterminatedDoctype, start));
            }
            if self.cursor.peek() == Some(b'>') {
                self.cursor.advance(1);
                return Ok(());
            }
            self.cursor.advance(1);
        }
    }

    fn parse_text(&mut self) -> Result<(), HtmlError> {
        self.tick_node()?;
        while let Some(b) = self.cursor.peek() {
            match b {
                b'<' => break,
                b'&' => validate_entity(&mut self.cursor)?,
                _ => self.cursor.advance(1),
            }
        }
        Ok(())
    }

    fn parse_element(&mut self, depth: usize) -> Result<(), HtmlError> {
        self.tick_node()?;
        let tag_start = self.cursor.position();
        self.cursor.advance(1);

        let tag_name = self.cursor.read_tag_name()?;

        self.parse_attributes()?;
        self.cursor.skip_ws();

        let self_closing = self.cursor.peek() == Some(b'/');
        if self_closing {
            self.cursor.advance(1);
        }

        if self.cursor.peek() != Some(b'>') {
            return Err(HtmlError::new(HtmlErrorKind::UnterminatedTag, tag_start));
        }
        self.cursor.advance(1);

        if self_closing || is_void_element(tag_name) {
            return Ok(());
        }

        if is_raw_text_element(tag_name) {
            return self.skip_raw_text(tag_name, tag_start);
        }

        self.parse_nodes(depth + 1)?;
        self.parse_closing_tag(tag_name, tag_start)
    }

    fn parse_attributes(&mut self) -> Result<(), HtmlError> {
        let mut count = 0usize;

        loop {
            self.cursor.skip_ws();
            match self.cursor.peek() {
                Some(b'>') | Some(b'/') | None => return Ok(()),
                _ => {}
            }

            self.parse_attribute()?;
            count = count.saturating_add(1);
            if count > self.limits.max_attribute_count {
                return Err(HtmlError::new(
                    HtmlErrorKind::MaxAttributeCountExceeded,
                    self.cursor.position(),
                ));
            }
        }
    }

    fn parse_attribute(&mut self) -> Result<(), HtmlError> {
        self.cursor.read_while(|b| {
            b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b':' || b == b'.'
        });

        self.cursor.skip_ws();

        if self.cursor.peek() != Some(b'=') {
            return Ok(());
        }
        self.cursor.advance(1);
        self.cursor.skip_ws();

        match self.cursor.peek() {
            Some(b'"') => self.parse_quoted_value(b'"'),
            Some(b'\'') => self.parse_quoted_value(b'\''),
            _ => {
                self.cursor.read_while(|b| {
                    !matches!(
                        b,
                        b' ' | b'\t' | b'\n' | b'\r' | b'>' | b'/' | b'"' | b'\'' | b'='
                    )
                });
                Ok(())
            }
        }
    }

    fn parse_quoted_value(&mut self, quote: u8) -> Result<(), HtmlError> {
        let start = self.cursor.position();
        self.cursor.advance(1);
        let content_start = self.cursor.position();

        loop {
            match self.cursor.peek() {
                None => return Err(HtmlError::new(HtmlErrorKind::UnterminatedAttribute, start)),
                Some(b) if b == quote => {
                    let len = self.cursor.position() - content_start;
                    if len > self.limits.max_attribute_value_len {
                        return Err(HtmlError::new(
                            HtmlErrorKind::MaxAttributeValueLengthExceeded,
                            content_start,
                        ));
                    }
                    self.cursor.advance(1);
                    return Ok(());
                }
                Some(b'&') => validate_entity(&mut self.cursor)?,
                _ => self.cursor.advance(1),
            }
        }
    }

    fn parse_closing_tag(&mut self, expected: &str, open_offset: usize) -> Result<(), HtmlError> {
        if !self.cursor.starts_with(b"</") {
            return Err(HtmlError::new(
                HtmlErrorKind::MismatchedClosingTag,
                self.cursor.position(),
            ));
        }
        self.cursor.advance(2);

        let close_name = self.cursor.read_tag_name()?;

        if !eq_ignore_ascii_case(close_name, expected) {
            return Err(HtmlError::new(
                HtmlErrorKind::MismatchedClosingTag,
                open_offset,
            ));
        }

        self.cursor.skip_ws();

        if self.cursor.peek() != Some(b'>') {
            return Err(HtmlError::new(
                HtmlErrorKind::UnterminatedTag,
                self.cursor.position(),
            ));
        }
        self.cursor.advance(1);
        Ok(())
    }

    fn skip_raw_text(&mut self, tag_name: &str, open_offset: usize) -> Result<(), HtmlError> {
        loop {
            if self.cursor.is_eof() {
                return Err(HtmlError::new(HtmlErrorKind::UnterminatedTag, open_offset));
            }
            if self.cursor.starts_with(b"</") {
                let saved = self.cursor.position();
                self.cursor.advance(2);
                if let Ok(name) = self.cursor.read_tag_name()
                    && eq_ignore_ascii_case(name, tag_name)
                {
                    self.cursor.skip_ws();
                    if self.cursor.peek() == Some(b'>') {
                        self.cursor.advance(1);
                        return Ok(());
                    }
                }
                self.cursor.advance(0);
                if self.cursor.position() == saved + 2 {
                    self.cursor.advance(1);
                }
                continue;
            }
            self.cursor.advance(1);
        }
    }
}

fn is_void_element(name: &str) -> bool {
    VOID_ELEMENTS.iter().any(|&v| eq_ignore_ascii_case(v, name))
}

fn is_raw_text_element(name: &str) -> bool {
    RAW_TEXT_ELEMENTS
        .iter()
        .any(|&v| eq_ignore_ascii_case(v, name))
}

fn eq_ignore_ascii_case(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.bytes()
        .zip(b.bytes())
        .all(|(x, y)| x.eq_ignore_ascii_case(&y))
}

/// Parses HTML input using [`DEFAULT_HTML_LIMITS`].
pub fn parse_html(bytes: &[u8]) -> Result<HtmlValue<'_>, HtmlError> {
    HtmlParser::new(bytes).parse()
}

pub fn parse_html_with_limits(
    bytes: &[u8],
    limits: HtmlLimits,
) -> Result<HtmlValue<'_>, HtmlError> {
    HtmlParser::new(bytes).with_limits(limits).parse()
}

pub fn parse_html_with_max_depth(
    bytes: &[u8],
    max_depth: usize,
) -> Result<HtmlValue<'_>, HtmlError> {
    HtmlParser::new(bytes).with_max_depth(max_depth).parse()
}

/// Performs fast HTML validation without keeping a parsed tree.
pub fn validate_html(bytes: &[u8]) -> Result<(), HtmlError> {
    HtmlParser::new(bytes).validate()
}

/// Reads and validates a HTML file from disk.
pub fn validate_html_file(path: &std::path::Path) -> Result<(), HtmlError> {
    let bytes = std::fs::read(path).map_err(|_| HtmlError::new(HtmlErrorKind::IoError, 0))?;
    validate_html(&bytes)
}

/// Extracts a lightweight list of tag and node markers from a HTML text input.
pub fn html_node_tags(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let doc = HtmlValue::Document;
    if doc.is_document() {
        out.push("document".to_owned());
    }
    let el = HtmlValue::Element;
    if el.is_element() {
        out.push("element".to_owned());
    }
    let comm = HtmlValue::Comment;
    if comm.is_comment() {
        out.push("comment".to_owned());
    }
    let dt = HtmlValue::Doctype;
    if dt.is_doctype() {
        out.push("doctype".to_owned());
    }
    for line in text.lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            let txt = HtmlValue::Text(trimmed);
            if let Some(s) = txt.as_text() {
                out.push(s.to_owned());
            }
        }
    }
    out
}

/// Performs stricter HTML validation, including duplicate-attribute and entity checks.
pub fn strict_validate_html(bytes: &[u8]) -> Result<(), HtmlError> {
    HtmlParser::new(bytes).validate()?;
    for (i, &b) in bytes.iter().enumerate() {
        if b == 0 {
            return Err(HtmlError::new(HtmlErrorKind::UnexpectedToken, i));
        }
    }
    if has_duplicate_html_attrs(bytes) {
        return Err(HtmlError::new(HtmlErrorKind::DuplicateAttribute, 0));
    }
    Ok(())
}

fn has_duplicate_html_attrs(bytes: &[u8]) -> bool {
    let text = match core::str::from_utf8(bytes) {
        Ok(t) => t,
        Err(_) => return false,
    };
    for chunk in text.split('<').skip(1) {
        let tag = match chunk.split('>').next() {
            Some(t) => t,
            None => continue,
        };
        if tag.starts_with('/') || tag.starts_with('!') || tag.starts_with('?') {
            continue;
        }
        let mut names: Vec<String> = Vec::new();
        let b = tag.as_bytes();
        let mut i = 0;
        while i < b.len() && !b[i].is_ascii_whitespace() {
            i += 1;
        }
        while i < b.len() {
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
            if i >= b.len() {
                break;
            }
            let start = i;
            while i < b.len() && b[i] != b'=' && !b[i].is_ascii_whitespace() && b[i] != b'/' {
                i += 1;
            }
            if i == start {
                i += 1;
                continue;
            }
            let name = tag[start..i].to_ascii_lowercase();
            if names.contains(&name) {
                return true;
            }
            names.push(name);
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < b.len() && b[i] == b'=' {
                i += 1;
                while i < b.len() && b[i].is_ascii_whitespace() {
                    i += 1;
                }
                if i < b.len() && (b[i] == b'"' || b[i] == b'\'') {
                    let q = b[i];
                    i += 1;
                    while i < b.len() && b[i] != q {
                        i += 1;
                    }
                    if i < b.len() {
                        i += 1;
                    }
                } else {
                    while i < b.len() && !b[i].is_ascii_whitespace() {
                        i += 1;
                    }
                }
            }
        }
    }
    false
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::parser::Format;
use crate::core::omni::parser::utf8_error;
use crate::core::omni::value::OmniValue;

pub(crate) fn parse_html_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    crate::desktop::html::parser::HtmlParser::new(input)
        .limits(crate::desktop::html::parser::DEFAULT_HTML_LIMITS)
        .parse()
        .map_err(|error| {
            let pos = error.line_column(input);
            ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
        })?;
    let text =
        core::str::from_utf8(input).map_err(|error| utf8_error(Format::Html, input, error))?;
    let mut parser = HtmlOmniParser { text, pos: 0 };
    parser.build_tree()
}

pub(crate) fn validate_html_omni(input: &[u8]) -> Result<(), ConvertError> {
    crate::desktop::html::validate_html(input).map_err(|error| {
        let pos = error.line_column(input);
        ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
    })
}

struct HtmlOmniParser<'a> {
    text: &'a str,
    pos: usize,
}

struct HtmlFrame {
    tag: String,
    attrs: Vec<(String, OmniValue)>,
    children: Vec<OmniValue>,
}

impl<'a> HtmlOmniParser<'a> {
    fn peek(&self) -> Option<char> {
        self.text[self.pos..].chars().next()
    }

    fn starts_with(&self, text: &str) -> bool {
        self.text[self.pos..].starts_with(text)
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(' ' | '\n' | '\r' | '\t')) {
            self.pos += 1;
        }
    }

    fn read_name(&mut self) -> String {
        let start = self.pos;
        while let Some(ch) = self.peek() {
            if ch.is_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':') {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
        self.text[start..self.pos].to_ascii_lowercase()
    }

    fn read_attr_value_lenient(&mut self) -> String {
        match self.peek() {
            Some('"') | Some('\'') => {
                let quote = self.peek().unwrap_or('"');
                self.pos += 1;
                let start = self.pos;
                while let Some(ch) = self.peek() {
                    if ch == quote {
                        let value = self.text[start..self.pos].to_owned();
                        self.pos += 1;
                        return value;
                    }
                    self.pos += ch.len_utf8();
                }
                self.text[start..self.pos].to_owned()
            }
            _ => {
                let start = self.pos;
                while !matches!(self.peek(), None | Some(' ' | '\t' | '\n' | '>' | '/')) {
                    let ch = self.peek().unwrap_or('>');
                    self.pos += ch.len_utf8();
                }
                self.text[start..self.pos].to_owned()
            }
        }
    }

    fn parse_attrs(&mut self) -> Vec<(String, OmniValue)> {
        let mut attrs = Vec::new();
        loop {
            self.skip_ws();
            if matches!(self.peek(), None | Some('>' | '/')) {
                break;
            }
            let name = self.read_name();
            if name.is_empty() {
                let ch = self.peek().unwrap_or('>');
                if ch != '>' && ch != '/' {
                    self.pos += ch.len_utf8();
                }
                continue;
            }
            self.skip_ws();
            if self.peek() == Some('=') {
                self.pos += 1;
                self.skip_ws();
                let value = self.read_attr_value_lenient();
                attrs.push((name, OmniValue::String(value)));
            } else {
                attrs.push((name, OmniValue::Bool(true)));
            }
        }
        attrs
    }

    fn skip_until(&mut self, end: &str) {
        while self.pos + end.len() <= self.text.len() {
            if self.text[self.pos..].starts_with(end) {
                self.pos += end.len();
                return;
            }
            let ch = self.text[self.pos..].chars().next().unwrap_or('\0');
            self.pos += ch.len_utf8();
        }
    }

    fn build_tree(&mut self) -> Result<OmniValue, ConvertError> {
        let mut stack: Vec<HtmlFrame> = Vec::new();
        let mut root_children = Vec::new();
        let mut text_buf = String::new();

        while self.pos < self.text.len() {
            if self.peek() == Some('<') {
                let trimmed = text_buf.trim().to_owned();
                if !trimmed.is_empty() {
                    if let Some(frame) = stack.last_mut() {
                        frame.children.push(OmniValue::String(trimmed));
                    } else {
                        root_children.push(OmniValue::String(trimmed));
                    }
                }
                text_buf.clear();
                self.pos += 1;

                if self.starts_with("!--") {
                    self.skip_until("-->");
                } else if self.starts_with("![CDATA[") {
                    self.pos += 8;
                    let start = self.pos;
                    self.skip_until("]]>");
                    let end = self.pos.saturating_sub(3);
                    let cdata = if start < end {
                        self.text[start..end].to_owned()
                    } else {
                        String::new()
                    };
                    if let Some(frame) = stack.last_mut() {
                        frame.children.push(OmniValue::String(cdata));
                    }
                } else if self.starts_with("!") || self.starts_with("?") {
                    self.skip_until(">");
                } else if self.starts_with("/") {
                    self.pos += 1;
                    let closing_tag = self.read_name();
                    self.skip_until(">");
                    if let Some(frame) = stack.pop() {
                        if frame.tag != closing_tag {
                            return Err(ConvertError::parse(format!(
                                "mismatched closing tag: expected </{}>, got </{}>",
                                frame.tag, closing_tag
                            )));
                        }
                        let element = html_frame_to_omni(frame);
                        if let Some(parent) = stack.last_mut() {
                            parent.children.push(element);
                        } else {
                            root_children.push(element);
                        }
                    }
                } else {
                    let tag = self.read_name();
                    let attrs = self.parse_attrs();
                    self.skip_ws();
                    let explicit_self_close = self.starts_with("/>");
                    if explicit_self_close {
                        self.pos += 2;
                    } else if self.peek() == Some('>') {
                        self.pos += 1;
                    }
                    let self_closing = explicit_self_close || html_is_void_element(&tag);
                    if self_closing {
                        let element = html_frame_to_omni(HtmlFrame {
                            tag,
                            attrs,
                            children: Vec::new(),
                        });
                        if let Some(parent) = stack.last_mut() {
                            parent.children.push(element);
                        } else {
                            root_children.push(element);
                        }
                    } else {
                        stack.push(HtmlFrame {
                            tag,
                            attrs,
                            children: Vec::new(),
                        });
                    }
                }
            } else {
                let ch = self.text[self.pos..].chars().next().unwrap_or('\0');
                text_buf.push(ch);
                self.pos += ch.len_utf8();
            }
        }

        while let Some(frame) = stack.pop() {
            let element = html_frame_to_omni(frame);
            if let Some(parent) = stack.last_mut() {
                parent.children.push(element);
            } else {
                root_children.push(element);
            }
        }

        if root_children.len() == 1 {
            Ok(root_children.remove(0))
        } else if root_children.is_empty() {
            Ok(OmniValue::Null)
        } else {
            Ok(OmniValue::Array(root_children))
        }
    }
}

fn html_frame_to_omni(frame: HtmlFrame) -> OmniValue {
    OmniValue::Map(vec![
        ("@tag".to_owned(), OmniValue::String(frame.tag)),
        ("@attrs".to_owned(), OmniValue::Map(frame.attrs)),
        ("@children".to_owned(), OmniValue::Array(frame.children)),
    ])
}

fn html_is_void_element(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

use crate::core::omni::parser::parse_error_with_context;
pub(crate) fn describe_omni(input: &[u8]) -> Result<Vec<String>, ConvertError> {
    let text = core::str::from_utf8(input).map_err(|e| utf8_error(Format::Html, input, e))?;
    crate::desktop::html::parse_html(input).map_err(|e| {
        parse_error_with_context(Format::Html, input, e.offset, format!("{:?}", e.kind))
    })?;
    Ok(crate::desktop::html::parser::html_node_tags(text))
}
