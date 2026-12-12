//! Shared compression, decompression and compressed-stream inspection.

#[cfg(any(
    feature = "flac",
    feature = "jpeg",
    feature = "png",
    feature = "webp",
    feature = "zip"
))]
pub(crate) mod compress;
pub(crate) mod decompress;
#[cfg(any(
    feature = "jpeg",
    feature = "pdf",
    feature = "png",
    feature = "webp",
    feature = "zip"
))]
pub(crate) mod reader;
