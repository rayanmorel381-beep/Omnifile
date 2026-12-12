//! Lightweight PDF parser implementation and document-shape checks.

use super::super::error::{PdfError, PdfErrorKind};
use super::super::value::PdfValue;
use super::lexer::Cursor;
use super::{objects::Objects, pages, xref};

/// Resource limits used to bound lightweight PDF inspection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PdfLimits {
    /// Maximum number of PDF objects the lightweight parser will inspect.
    pub max_objects: usize,
}

/// Conservative default limits for PDF parsing and validation.
pub const DEFAULT_PDF_LIMITS: PdfLimits = PdfLimits {
    max_objects: 100_000,
};

/// Lightweight PDF parser configured through [`PdfLimits`].
pub struct PdfParser<'a> {
    cursor: Cursor<'a>,
    limits: PdfLimits,
}

pub(in crate::desktop::pdf) struct Document<'a> {
    pub(in crate::desktop::pdf) version: (u8, u8),
    pub(in crate::desktop::pdf) objects: Objects<'a>,
}

impl<'a> PdfParser<'a> {
    /// Creates a parser with [`DEFAULT_PDF_LIMITS`].
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self {
            cursor: Cursor::new(bytes),
            limits: DEFAULT_PDF_LIMITS,
        }
    }

    /// Replaces the active PDF inspection limits.
    pub const fn limits(mut self, limits: PdfLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Reads the header version and counts active pages in page-tree order.
    pub fn parse(mut self) -> Result<PdfValue, PdfError> {
        let Document { version, objects } = self.document()?;
        let page_count = pages::visit(&objects, false, |_, _, _| Some(()))
            .ok_or_else(|| self.invalid_object())?;
        Ok(PdfValue::Document {
            version,
            page_count,
        })
    }

    /// Checks the PDF cross-references and active page tree without extracting text.
    pub fn validate(self) -> Result<(), PdfError> {
        self.parse().map(|_| ())
    }

    pub(in crate::desktop::pdf) fn document(&mut self) -> Result<Document<'a>, PdfError> {
        let version = self.parse_header()?;
        let input = self.cursor.bytes();
        if !input.windows(9).any(|w| w == b"startxref") {
            return Err(PdfError::new(PdfErrorKind::MissingStartxref, input.len()));
        }
        let mut remaining = Some(self.limits.max_objects);
        let index = xref::Index::read(input, &mut remaining).ok_or_else(|| {
            if remaining.is_none() {
                PdfError::new(PdfErrorKind::MaxObjectsExceeded, self.cursor.position())
            } else {
                self.invalid_object()
            }
        })?;
        Ok(Document {
            version,
            objects: Objects::new(input, index),
        })
    }

    pub(in crate::desktop::pdf) fn invalid_object(&self) -> PdfError {
        PdfError::new(PdfErrorKind::InvalidObject, self.cursor.position())
    }

    fn parse_header(&mut self) -> Result<(u8, u8), PdfError> {
        if !self.cursor.starts_with(b"%PDF-") {
            return Err(PdfError::new(PdfErrorKind::InvalidHeader, 0));
        }
        self.cursor.advance(5);
        let major = self
            .cursor
            .next()
            .ok_or(PdfError::new(PdfErrorKind::InvalidHeader, 5))?;
        let dot = self
            .cursor
            .next()
            .ok_or(PdfError::new(PdfErrorKind::InvalidHeader, 6))?;
        let minor = self
            .cursor
            .next()
            .ok_or(PdfError::new(PdfErrorKind::InvalidHeader, 7))?;
        if !major.is_ascii_digit() || dot != b'.' || !minor.is_ascii_digit() {
            return Err(PdfError::new(PdfErrorKind::InvalidHeader, 5));
        }
        self.cursor.skip_whitespace();
        Ok((major - b'0', minor - b'0'))
    }
}

/// Parses PDF bytes using [`DEFAULT_PDF_LIMITS`].
pub fn parse_pdf(bytes: &[u8]) -> Result<PdfValue, PdfError> {
    PdfParser::new(bytes).parse()
}

/// Performs fast PDF validation without returning document metadata.
pub fn validate_pdf(bytes: &[u8]) -> Result<(), PdfError> {
    PdfParser::new(bytes).validate()
}

/// Reads and validates a PDF file from disk.
pub fn validate_pdf_file(path: &std::path::Path) -> Result<(), PdfError> {
    let bytes = std::fs::read(path).map_err(|_| PdfError::new(PdfErrorKind::IoError, 0))?;
    validate_pdf(&bytes)
}

/// Checks the active page tree and its cross-reference chain.
pub fn strict_validate_pdf(bytes: &[u8]) -> Result<(), PdfError> {
    validate_pdf(bytes)
}

/// Extracts descriptive tags such as version and page-count hints from PDF text.
pub fn pdf_describe_tags(input: &str) -> Vec<String> {
    parse_pdf(input.as_bytes()).map_or_else(|_| vec!["document".to_owned()], describe_tags)
}

pub(crate) fn describe_tags(doc: PdfValue) -> Vec<String> {
    let version = doc.version();
    let page_count = doc.page_count();
    let mut tags = vec![
        "document".to_owned(),
        format!("pdf-{}.{}", version.0, version.1),
    ];
    if page_count > 0 {
        tags.push(format!("{page_count}-pages"));
    }
    tags
}
