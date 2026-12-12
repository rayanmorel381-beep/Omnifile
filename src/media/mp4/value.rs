pub(super) const MAX_BOXES: usize = 100_000;
pub(super) const MAX_DEPTH: usize = 12;
pub(super) const MAX_INPUT: usize = 64 * 1024 * 1024;
pub(super) const MAX_ENTRIES: usize = 2_000_000;

#[derive(Debug)]
pub(super) struct Atom {
    pub kind: [u8; 4],
    pub body: Body,
}

#[derive(Debug)]
pub(super) enum Body {
    Raw(Vec<u8>),
    Children(Vec<Atom>),
    Offsets(Vec<Offset>),
}

#[derive(Debug)]
pub(super) struct Offset {
    pub media: usize,
    pub byte: usize,
}

impl Atom {
    pub fn children(&self) -> &[Self] {
        match &self.body {
            Body::Children(children) => children,
            _ => &[],
        }
    }

    pub fn find(&self, kind: &[u8; 4]) -> Option<&Self> {
        self.children().iter().find(|atom| &atom.kind == kind)
    }

    pub fn raw(&self) -> &[u8] {
        match &self.body {
            Body::Raw(raw) => raw,
            _ => &[],
        }
    }
}

pub(super) fn container(kind: &[u8; 4]) -> bool {
    matches!(
        kind,
        b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl" | b"edts" | b"dinf"
    )
}

pub(super) fn unsupported(kind: &[u8; 4], top: bool) -> bool {
    matches!(
        kind,
        b"moof" | b"mvex" | b"mfra" | b"sidx" | b"saio" | b"uuid" | b"cmov" | b"iloc"
    ) || top && matches!(kind, b"meta" | b"styp" | b"ssix")
}
