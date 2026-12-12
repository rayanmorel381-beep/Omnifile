//! Format-neutral input plumbing.
//!
//! This module owns only the boundary between an `Read`/filesystem source and
//! the byte-oriented Omni parser. Format-specific decoding stays in the
//! format modules and is selected by `core::omni::codec`.

use super::{errors::ConvertError, format::Format, parser, value::OmniValue};
use std::io::Read;
use std::path::Path;

pub(crate) fn read_all<R: Read>(reader: &mut R) -> Result<Vec<u8>, ConvertError> {
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .map_err(|error| ConvertError::parse(error.to_string()))?;
    Ok(bytes)
}

pub(crate) fn parse_reader<R: Read>(
    format: Format,
    reader: &mut R,
) -> Result<OmniValue, ConvertError> {
    parser::parse_bytes(format, &read_all(reader)?)
}

pub(crate) fn read_file(format: Format, path: &Path) -> Result<OmniValue, ConvertError> {
    let bytes = std::fs::read(path).map_err(|error| ConvertError::parse(error.to_string()))?;
    parser::parse_bytes(format, &bytes)
}

pub(crate) fn read_file_bytes(path: &Path) -> Result<Vec<u8>, ConvertError> {
    std::fs::read(path).map_err(|error| ConvertError::parse(error.to_string()))
}

#[cfg(feature = "pdf")]
fn pdf_error(
    input: &[u8],
    error: crate::desktop::pdf::error::PdfError,
) -> super::errors::ConvertError {
    let pos = error.line_column(input);
    super::errors::ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
}

#[cfg(feature = "pdf")]
pub(super) fn validate_native_pdf(input: &[u8]) -> Result<(), super::errors::ConvertError> {
    crate::desktop::pdf::validate_pdf(input).map_err(|error| pdf_error(input, error))
}

#[cfg(feature = "pdf")]
pub(super) fn read_native_pdf(
    input: &[u8],
) -> Result<super::value::OmniValue, super::errors::ConvertError> {
    let (doc, text) = crate::desktop::pdf::reader::extract::extract(input)
        .map_err(|error| pdf_error(input, error))?;
    Ok(super::value::OmniValue::Map(pdf_summary(doc, text)))
}

#[cfg(feature = "pdf")]
fn pdf_summary(
    doc: crate::desktop::pdf::PdfValue,
    text: String,
) -> Vec<(String, super::value::OmniValue)> {
    use super::value::OmniValue;
    let (major, minor) = doc.version();
    let mut fields = vec![
        (
            "version".into(),
            OmniValue::String(format!("{major}.{minor}")),
        ),
        (
            "page_count".into(),
            OmniValue::Integer(doc.page_count() as i64),
        ),
    ];
    if !text.is_empty() {
        fields.push(("text".into(), OmniValue::String(text)));
    }
    fields
}

#[cfg(feature = "pdf")]
pub(super) fn read_pdf_for_conversion(
    input: &[u8],
    languages: &str,
    strict: bool,
) -> Result<super::value::OmniValue, super::errors::ConvertError> {
    use super::{errors::ConvertError, value::OmniValue};
    let native = crate::desktop::pdf::reader::extract::extract(input);
    let (doc, text, native_error) = match native {
        Ok((doc, text)) => (doc, text, None),
        Err(error) => {
            let doc =
                crate::desktop::pdf::parse_pdf(input).map_err(|error| pdf_error(input, error))?;
            (doc, String::new(), Some(error))
        }
    };
    let recognized = recognize_pdf(input, doc.page_count(), languages);
    match recognized {
        Ok(ocr) if text.trim().is_empty() => Ok(OmniValue::Map(pdf_summary(doc, ocr))),
        Ok(ocr) => {
            let mut fields = pdf_summary(doc, text);
            if !ocr.is_empty() {
                fields.push(("ocr_text".into(), OmniValue::String(ocr)));
            }
            Ok(OmniValue::Map(fields))
        }
        Err(error) if strict => Err(ConvertError::parse(error)),
        Err(error) if !text.trim().is_empty() => {
            let mut fields = pdf_summary(doc, text);
            fields.push(("ocr_error".into(), OmniValue::String(error)));
            Ok(OmniValue::Map(fields))
        }
        Err(error) => {
            Err(native_error
                .map_or_else(|| ConvertError::parse(error), |err| pdf_error(input, err)))
        }
    }
}

#[cfg(feature = "pdf")]
fn recognize_pdf(input: &[u8], pages: usize, languages: &str) -> Result<String, String> {
    use super::ocr::recognize::Recognizer;
    use crate::desktop::pdf::reader::raster::raster_page;

    if input.len() > 128 * 1024 * 1024 {
        return Err("PDF exceeds the 128 MiB OCR input limit".into());
    }
    if pages > 100 {
        return Err("PDF exceeds the 100-page OCR limit".into());
    }
    if pages == 0 {
        return Ok(String::new());
    }
    let engine = Recognizer::new(languages).map_err(|error| format!("PDF OCR: {error}"))?;
    recognize_pages(pages, |page| {
        let image = raster_page(input, page, engine.deadline)?;
        engine.image(&image)
    })
}

#[cfg(feature = "pdf")]
fn recognize_pages(
    pages: usize,
    mut scan: impl FnMut(usize) -> Result<String, String>,
) -> Result<String, String> {
    let mut text = String::new();
    for page in 1..=pages {
        let found = scan(page).map_err(|error| format!("PDF OCR, page {page}: {error}"))?;
        let found = found.trim();
        if found.is_empty() {
            continue;
        }
        if text.len() + found.len() + 1 > 16 * 1024 * 1024 {
            return Err("PDF exceeds the 16 MiB recognized text limit".into());
        }
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(found);
    }
    Ok(text)
}
