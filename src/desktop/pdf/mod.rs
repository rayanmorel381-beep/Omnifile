//! PDF support for Omnifile.
//!
//! The PDF implementation in this workspace is intentionally lightweight. It is
//! aimed at safe inspection, validation, and coarse conversion workflows rather
//! than full specification coverage or layout-faithful rendering.
//!
//! ## What this module does
//!
//! - detect basic PDF structure and version information
//! - validate that the document looks structurally plausible
//! - expose a compact `PdfValue` summary for downstream logic
//! - generate paginated PDF text using the standard Latin font
//!
//! ## What it does not try to be
//!
//! - a full PDF interpreter
//! - a font/layout engine
//! - a replacement for dedicated PDF processing libraries
//!
//! This trade-off keeps the crate dependency-free and predictable while still
//! making PDF participate in the broader Omnifile conversion pipeline.

pub(crate) mod encoding;
pub mod error;
mod filters;
pub(crate) mod layout;
pub mod value;

pub mod parser;
pub(crate) mod reader;
pub mod writer;

pub use error::PdfErrorKind;
pub use parser::{parse_pdf, validate_pdf};
pub use value::PdfValue;
