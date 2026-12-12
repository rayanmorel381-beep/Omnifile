#![cfg(feature = "pdf")]

use omnifile::api::{Format, convert};

#[test]
fn markdown_export_retains_readme_symbols() {
    let source = "# Documentation\n\nRust → PDF ✓\n\n~~~text\n├── archive\n└── export\n~~~\n";
    let pdf = convert(Format::Markdown, Format::Pdf, source.as_bytes()).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    let extracted = String::from_utf8(convert(Format::Pdf, Format::Json, &pdf).unwrap()).unwrap();
    for token in ["→", "✓", "├──", "└──"] {
        assert!(
            extracted.contains(token),
            "{token:?} missing in {extracted}"
        );
    }
}

#[test]
fn unknown_unicode_is_not_silently_substituted() {
    let source = "{\"symbol\":\"🦀\"}";
    assert!(convert(Format::Json, Format::Pdf, source.as_bytes()).is_err());
}
