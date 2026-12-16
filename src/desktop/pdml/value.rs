#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdmlDocument<'a> {
    pub(crate) creator: Option<&'a str>,
    pub(crate) version: Option<&'a str>,
    pub(crate) time: Option<&'a str>,
    pub(crate) capture_file: Option<&'a str>,
    pub(crate) packets: Vec<PdmlPacket<'a>>,
}

impl<'a> PdmlDocument<'a> {
    pub fn creator(&self) -> Option<&'a str> {
        self.creator
    }

    pub fn version(&self) -> Option<&'a str> {
        self.version
    }

    pub fn time(&self) -> Option<&'a str> {
        self.time
    }

    pub fn capture_file(&self) -> Option<&'a str> {
        self.capture_file
    }

    pub fn packets(&self) -> &[PdmlPacket<'a>] {
        &self.packets
    }

    pub fn is_empty(&self) -> bool {
        self.packets.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdmlPacket<'a> {
    pub(crate) nodes: Vec<PdmlNode<'a>>,
}

impl<'a> PdmlPacket<'a> {
    pub fn nodes(&self) -> &[PdmlNode<'a>] {
        &self.nodes
    }

    pub fn find(&self, name: &str) -> Option<&PdmlNode<'a>> {
        self.nodes.iter().find(|n| n.name == Some(name))
    }
}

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
    pub fn is_proto(&self) -> bool {
        self.tag == "proto"
    }

    pub fn is_field(&self) -> bool {
        self.tag == "field"
    }

    pub fn is_text(&self) -> bool {
        self.tag == "#text"
    }

    pub fn tag(&self) -> &'a str {
        self.tag
    }

    pub fn name(&self) -> Option<&'a str> {
        self.name
    }

    pub fn showname(&self) -> Option<&'a str> {
        self.showname
    }

    pub fn show(&self) -> Option<&'a str> {
        self.show
    }

    pub fn value(&self) -> Option<&'a str> {
        self.value
    }

    pub fn pos(&self) -> Option<&'a str> {
        self.pos
    }

    pub fn size(&self) -> Option<&'a str> {
        self.size
    }

    pub fn hide(&self) -> Option<&'a str> {
        self.hide
    }

    pub fn hidden(&self) -> bool {
        matches!(self.hide, Some("yes") | Some("true") | Some("1"))
    }

    pub fn text(&self) -> Option<&'a str> {
        self.text
    }

    pub fn pos_u64(&self) -> Option<u64> {
        self.pos.and_then(|s| s.trim().parse().ok())
    }

    pub fn size_u64(&self) -> Option<u64> {
        self.size.and_then(|s| s.trim().parse().ok())
    }

    pub fn children(&self) -> &[PdmlNode<'a>] {
        &self.children
    }

    pub fn child(&self, name: &str) -> Option<&PdmlNode<'a>> {
        self.children.iter().find(|n| n.name == Some(name))
    }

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
