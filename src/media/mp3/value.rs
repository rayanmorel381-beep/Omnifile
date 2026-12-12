use super::lexer::Header;

pub(super) const MAX_BYTES: usize = 64 * 1024 * 1024;
pub(super) const MAX_FRAMES: usize = 100_000;

#[derive(Debug)]
pub(super) struct Stream<'a> {
    pub(super) id3v2: Option<&'a [u8]>,
    pub(super) frames: Vec<Frame<'a>>,
    pub(super) id3v1: Option<&'a [u8]>,
}

#[derive(Debug)]
pub(super) struct Frame<'a> {
    pub(super) header: Header,
    // Preserve CRC, side information, main data and ancillary bits as encoded.
    pub(super) payload: &'a [u8],
}
