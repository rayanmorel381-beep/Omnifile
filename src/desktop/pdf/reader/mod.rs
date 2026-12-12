//! PDF text extraction and optional local character recognition.

mod cmap;
mod content;
mod extract;
mod fonts;
pub(crate) mod ocr;

pub(crate) use extract::{parse_pdf_omni, summary, validate_pdf_omni};
