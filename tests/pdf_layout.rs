#![cfg(feature = "pdf")]

use omnifile::api::{
    self, Format, PdfImageAsset, conversion_image_references, convert_with_pdf_images,
};

const SOURCE: &[u8] = b"# Heading\n\n[![Local image](assets/test.jpg)](https://example.com)\n\
\n**Bold** and *italic*.\n\n| Format | Status |\n| --- | --- |\n| PDF | Rendered |\n\
\n```text\nhierarchy\n```\n\n![Missing](other.jpg)\n";

#[test]
fn layout_embeds_image_and_writes_styled_content() {
    assert_eq!(
        conversion_image_references(Format::Markdown, Format::Pdf, SOURCE).unwrap(),
        ["assets/test.jpg", "other.jpg"]
    );
    let image = PdfImageAsset {
        source: "assets/test.jpg",
        jpeg: include_bytes!("fixtures/layout.jpg"),
    };
    let rendered =
        convert_with_pdf_images(Format::Markdown, Format::Pdf, SOURCE, &[image]).unwrap();
    let pdf = std::str::from_utf8(&rendered).unwrap();
    for token in [
        "/BaseFont /Helvetica-Bold",
        "/BaseFont /Courier",
        "/Subtype /Image",
        "/Width 160 /Height 44",
        "/Im0 Do",
    ] {
        assert!(pdf.contains(token), "missing {token}");
    }
    let text =
        String::from_utf8(api::convert(Format::Pdf, Format::Json, &rendered).unwrap()).unwrap();
    for token in [
        "Heading",
        "Bold",
        "Render",
        "hierarchy",
        "Image unavailable",
    ] {
        assert!(text.contains(token), "missing {token} in {text}");
    }
    assert!(!text.contains("Image unavailable: Local image"));
}
