#[cfg(feature = "aac")]
pub(crate) mod aac;
#[cfg(feature = "aiff")]
pub mod aiff;
#[cfg(feature = "flac")]
pub mod flac;
#[cfg(feature = "jpeg")]
pub(crate) mod jpeg;
#[cfg(feature = "m4a")]
pub(crate) mod m4a;
#[cfg(any(test, feature = "mkv"))]
pub(crate) mod mkv;
#[cfg(feature = "mov")]
pub(crate) mod mov;
#[cfg(feature = "mp3")]
pub mod mp3;
#[cfg(any(test, feature = "mp4"))]
pub mod mp4;
#[cfg(feature = "ogg")]
pub(crate) mod ogg;
#[cfg(feature = "opus")]
pub(crate) mod opus;
#[cfg(feature = "png")]
pub mod png;
#[cfg(feature = "svg")]
pub(crate) mod svg;
#[cfg(feature = "tiff")]
pub(crate) mod tiff;
#[cfg(feature = "wav")]
pub mod wave;
#[cfg(feature = "webm")]
pub(crate) mod webm;
#[cfg(feature = "webp")]
pub(crate) mod webp;

#[cfg(any(feature = "aac", feature = "ogg"))]
mod packet_data;
