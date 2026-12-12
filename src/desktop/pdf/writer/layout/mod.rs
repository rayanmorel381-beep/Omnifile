//! PDF document composition from format-neutral blocks and styles.

mod assets;
mod blocks;
mod document;
mod flow;
mod inline;
mod table;
mod widths;

pub(crate) mod render;

pub use assets::PdfImageAsset;
