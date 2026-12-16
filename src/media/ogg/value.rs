use crate::api::ConvertError;

pub(super) const MAX_INPUT: usize = 32 * 1024 * 1024;
pub(super) const MAX_PAGES: usize = 16_384;
pub(super) const REPRESENTATION: &str = "ogg-pages-v1";

pub(in crate::media) struct Page<'a> {
    pub(in crate::media) flags: u8,
    pub(in crate::media) granule: i64,
    pub(in crate::media) serial: u32,
    pub(in crate::media) sequence: u32,
    pub(in crate::media) segments: &'a [u8],
    pub(in crate::media) payload: &'a [u8],
}

pub(super) fn bad(message: &str) -> ConvertError {
    ConvertError::parse(format!("ogg: {message}"))
}
