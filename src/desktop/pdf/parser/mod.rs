//! PDF structure, objects, cross-references, and validation.

mod document;
pub(super) mod lexer;
pub(super) mod objects;
pub(super) mod pages;
mod strings;
pub(super) mod syntax;
mod xref;
mod xref_stream;

pub(super) use document::Document;
pub(crate) use document::describe_tags;
pub use document::{
    DEFAULT_PDF_LIMITS, PdfLimits, PdfParser, parse_pdf, pdf_describe_tags, strict_validate_pdf,
    validate_pdf, validate_pdf_file,
};
