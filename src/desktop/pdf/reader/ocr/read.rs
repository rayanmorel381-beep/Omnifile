use super::process;

use std::{
    process::Command,
    time::{Duration, Instant},
};

use crate::{
    api::ConvertError,
    desktop::pdf::{PdfValue, parser::PdfParser},
};

const PAGE_SIZE: &str = "3000";
const MAX_IMAGE: u64 = 10 * 1024 * 1024;
const MAX_TEXT: u64 = 1024 * 1024;
const MAX_INPUT: usize = 128 * 1024 * 1024;
const MAX_OCR_PAGES: usize = 100;

/// Converts a PDF, recognizing pages without embedded text using local tools.
/// Language codes such as `eng+fra` must be installed in Tesseract.
pub(crate) fn read_with_ocr(
    input: &[u8],
    languages: &str,
) -> Result<(PdfValue, String), ConvertError> {
    if languages.len() > 128
        || !languages.split('+').all(|code| {
            !code.is_empty() && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        })
    {
        return Err(ConvertError::parse(
            "invalid OCR languages; use codes like eng+fra",
        ));
    }
    let mut budget = None;
    let mut scanned = 0;
    PdfParser::new(input).extract_with_ocr(|page| {
        if input.len() > MAX_INPUT {
            return Err(ConvertError::parse(
                "PDF exceeds the 128 MiB OCR input limit",
            ));
        }
        if scanned == MAX_OCR_PAGES {
            return Err(ConvertError::parse("PDF exceeds the 100-page OCR limit"));
        }
        let deadline = match budget {
            Some(deadline) => deadline,
            None => {
                let deadline = Instant::now() + Duration::from_secs(180);
                check_languages(languages, deadline).map_err(|error| page_error(page, error))?;
                budget = Some(deadline);
                deadline
            }
        };
        scanned += 1;
        recognize(input, page, languages, deadline).map_err(|error| page_error(page, error))
    })
}

fn check_languages(languages: &str, deadline: Instant) -> Result<(), String> {
    let output = process::run(
        "tesseract",
        Command::new("tesseract").arg("--list-langs"),
        &[],
        MAX_TEXT,
        deadline,
    )?;
    let names = String::from_utf8(output).map_err(|e| e.to_string())?;
    for code in languages.split('+') {
        if !names.lines().skip(1).any(|name| name.trim() == code) {
            return Err(format!("Tesseract language data not installed: {code}"));
        }
    }
    Ok(())
}

fn recognize(
    pdf: &[u8],
    page: usize,
    languages: &str,
    deadline: Instant,
) -> Result<String, String> {
    let page = page.to_string();
    let image = process::run(
        "pdftoppm",
        Command::new("pdftoppm").args([
            "-f",
            &page,
            "-l",
            &page,
            "-singlefile",
            "-gray",
            "-scale-to",
            PAGE_SIZE,
            "-",
        ]),
        pdf,
        MAX_IMAGE,
        deadline,
    )?;
    if !image.starts_with(b"P5\n") {
        return Err("pdftoppm did not return a grayscale page".to_owned());
    }
    let output = process::run(
        "tesseract",
        Command::new("tesseract")
            .args(["stdin", "stdout", "-l", languages])
            .env("OMP_THREAD_LIMIT", "1"),
        &image,
        MAX_TEXT,
        deadline,
    )?;
    String::from_utf8(output).map_err(|e| format!("invalid OCR text: {e}"))
}

fn page_error(page: usize, error: String) -> ConvertError {
    ConvertError::parse(format!("PDF OCR, page {page}: {error}"))
}
