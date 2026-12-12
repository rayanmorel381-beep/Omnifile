#![cfg(feature = "pdf")]

use omnifile::api::{Format, convert, convert_pdf_with_ocr, parse_bytes};
use std::process::Command;

const INPUT: &[u8] = include_bytes!("fixtures/ocr_mixed.pdf");

fn local_ocr_available() -> bool {
    Command::new("pdftoppm")
        .arg("-v")
        .output()
        .is_ok_and(|output| output.status.success())
        && Command::new("tesseract")
            .arg("--list-langs")
            .output()
            .is_ok_and(|output| {
                output.status.success()
                    && String::from_utf8_lossy(&output.stdout)
                        .lines()
                        .any(|language| language.trim() == "eng")
            })
}

#[test]
fn ocr_reads_every_page_without_discarding_native_text() {
    let native = parse_bytes(Format::Pdf, INPUT).unwrap();
    let fields = native.as_map().unwrap();
    assert!(
        fields
            .iter()
            .any(|(key, value)| { key == "text" && value.as_str() == Some("NATIVE HEADER") })
    );
    assert!(!fields.iter().any(|(key, _)| key.starts_with("ocr")));
    assert_eq!(convert(Format::Pdf, Format::Pdf, INPUT).unwrap(), INPUT);
    if !local_ocr_available() {
        eprintln!("Poppler or Tesseract eng unavailable; checked native path only");
        return;
    }
    for result in [
        convert(Format::Pdf, Format::Json, INPUT),
        convert_pdf_with_ocr(INPUT, Format::Json, "eng"),
    ] {
        let json = parse_bytes(Format::Json, &result.unwrap()).unwrap();
        let fields = json.as_map().unwrap();
        let field = |key| {
            fields
                .iter()
                .find(|(name, _)| name == key)
                .and_then(|(_, value)| value.as_str())
        };
        assert_eq!(field("text"), Some("NATIVE HEADER"));
        let recognized = field("ocr_text").unwrap();
        let mixed = recognized.find("MIXED PAGE IMAGE").unwrap();
        let scanned = recognized.find("SCAN SECOND PAGE").unwrap();
        assert!(mixed < scanned, "{recognized}");
        assert!(field("ocr_error").is_none());
    }
}

#[test]
fn explicit_ocr_reports_invalid_language_without_running_tools() {
    let result = convert_pdf_with_ocr(INPUT, Format::Json, "eng+");
    assert!(
        result
            .unwrap_err()
            .to_string()
            .contains("invalid OCR languages")
    );
}
