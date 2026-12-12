//! PDML value model for parsed Packet Details Markup Language documents.

/// A parsed PDML document: the `<pdml>` root and its packets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdmlDocument<'a> {
    pub(crate) creator: Option<&'a str>,
    pub(crate) version: Option<&'a str>,
    pub(crate) time: Option<&'a str>,
    pub(crate) capture_file: Option<&'a str>,
    pub(crate) packets: Vec<PdmlPacket<'a>>,
}

impl<'a> PdmlDocument<'a> {
    /// Returns the `creator` attribute (for example `wireshark/4.2.0`).
    pub fn creator(&self) -> Option<&'a str> {
        self.creator
    }

    /// Returns the `version` attribute of the `<pdml>` root.
    pub fn version(&self) -> Option<&'a str> {
        self.version
    }

    /// Returns the `time` attribute of the `<pdml>` root.
    pub fn time(&self) -> Option<&'a str> {
        self.time
    }

    /// Returns the `capture_file` attribute of the `<pdml>` root.
    pub fn capture_file(&self) -> Option<&'a str> {
        self.capture_file
    }

    /// Returns the parsed packets.
    pub fn packets(&self) -> &[PdmlPacket<'a>] {
        &self.packets
    }

    /// Returns `true` when the document contains no packets.
    pub fn is_empty(&self) -> bool {
        self.packets.is_empty()
    }
}

/// A single `<packet>` element: its top-level `<proto>` nodes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdmlPacket<'a> {
    pub(crate) nodes: Vec<PdmlNode<'a>>,
}

impl<'a> PdmlPacket<'a> {
    /// Returns the top-level nodes of the packet.
    pub fn nodes(&self) -> &[PdmlNode<'a>] {
        &self.nodes
    }

    /// Returns the first node whose `name` attribute equals `name`.
    pub fn find(&self, name: &str) -> Option<&PdmlNode<'a>> {
        self.nodes.iter().find(|n| n.name == Some(name))
    }
}

/// A generic PDML node: a `<proto>`, a `<field>`, or a text fragment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdmlNode<'a> {
    pub(crate) tag: &'a str,
    pub(crate) name: Option<&'a str>,
    pub(crate) showname: Option<&'a str>,
    pub(crate) show: Option<&'a str>,
    pub(crate) value: Option<&'a str>,
    pub(crate) pos: Option<&'a str>,
    pub(crate) size: Option<&'a str>,
    pub(crate) hide: Option<&'a str>,
    pub(crate) text: Option<&'a str>,
    pub(crate) children: Vec<PdmlNode<'a>>,
}

impl<'a> PdmlNode<'a> {
    /// Returns `true` when this node is a `<proto>` element.
    pub fn is_proto(&self) -> bool {
        self.tag == "proto"
    }

    /// Returns `true` when this node is a `<field>` element.
    pub fn is_field(&self) -> bool {
        self.tag == "field"
    }

    /// Returns `true` when this node is a literal text fragment.
    pub fn is_text(&self) -> bool {
        self.tag == "#text"
    }

    /// Returns the element tag: `proto`, `field`, `packet` or `#text`.
    pub fn tag(&self) -> &'a str {
        self.tag
    }

    /// Returns the `name` attribute, stable across PDML versions.
    pub fn name(&self) -> Option<&'a str> {
        self.name
    }

    /// Returns the `showname` attribute (the human-readable label).
    pub fn showname(&self) -> Option<&'a str> {
        self.showname
    }

    /// Returns the `show` attribute (the display value).
    pub fn show(&self) -> Option<&'a str> {
        self.show
    }

    /// Returns the `value` attribute (raw bytes as hex, when present).
    pub fn value(&self) -> Option<&'a str> {
        self.value
    }

    /// Returns the `pos` attribute (byte offset in the frame, when present).
    pub fn pos(&self) -> Option<&'a str> {
        self.pos
    }

    /// Returns the `size` attribute (length in bytes, when present).
    pub fn size(&self) -> Option<&'a str> {
        self.size
    }

    /// Returns the `hide` attribute (`yes`/`no`, when present).
    pub fn hide(&self) -> Option<&'a str> {
        self.hide
    }

    /// Returns `true` when the node is marked hidden.
    pub fn hidden(&self) -> bool {
        matches!(self.hide, Some("yes") | Some("true") | Some("1"))
    }

    /// Returns the literal text content of the node, when present.
    pub fn text(&self) -> Option<&'a str> {
        self.text
    }

    /// Parses the `pos` attribute as an integer offset.
    pub fn pos_u64(&self) -> Option<u64> {
        self.pos.and_then(|s| s.trim().parse().ok())
    }

    /// Parses the `size` attribute as an integer length.
    pub fn size_u64(&self) -> Option<u64> {
        self.size.and_then(|s| s.trim().parse().ok())
    }

    /// Returns the direct child nodes.
    pub fn children(&self) -> &[PdmlNode<'a>] {
        &self.children
    }

    /// Returns the first direct child whose `name` attribute equals `name`.
    pub fn child(&self, name: &str) -> Option<&PdmlNode<'a>> {
        self.children.iter().find(|n| n.name == Some(name))
    }

    /// Decodes the `value` attribute as little-endian ordered bytes.
    pub fn raw_bytes(&self) -> Option<Vec<u8>> {
        let hex = self.value?;
        if hex.len() % 2 != 0 {
            return None;
        }
        let bytes = hex.as_bytes();
        let mut out = Vec::with_capacity(hex.len() / 2);
        let mut idx = 0usize;
        while idx < bytes.len() {
            let hi = hex_nibble(bytes[idx])?;
            let lo = hex_nibble(bytes[idx + 1])?;
            out.push((hi << 4) | lo);
            idx += 2;
        }
        Some(out)
    }
}

#[inline]
fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
