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

fn field<'a>(value: &'a api::OmniValue, key: &str) -> &'a api::OmniValue {
    value
        .as_map()
        .unwrap()
        .iter()
        .find(|(name, _)| name == key)
        .map(|(_, v)| v)
        .unwrap()
}

fn coords(values: &[f64]) -> api::OmniValue {
    api::OmniValue::Array(values.iter().copied().map(api::OmniValue::Float).collect())
}

#[test]
fn written_layout_is_visible_to_the_reader() {
    let image = PdfImageAsset {
        source: "assets/test.jpg",
        jpeg: include_bytes!("fixtures/layout.jpg"),
    };
    let pdf = convert_with_pdf_images(Format::Markdown, Format::Pdf, SOURCE, &[image]).unwrap();
    let value = api::read_pdf_layout(&pdf).unwrap();
    let page = &field(&value, "pages").as_array().unwrap()[0];
    assert_eq!(field(page, "media_box"), &coords(&[0.0, 0.0, 612.0, 792.0]));
    let text = field(page, "text_runs").as_array().unwrap();
    let title = text
        .iter()
        .find(|run| field(run, "text").as_str() == Some("Heading"))
        .unwrap();
    assert!(matches!(field(title, "origin"), api::OmniValue::Array(xy) if xy.len() == 2));
    let image = &field(page, "images").as_array().unwrap()[0];
    assert_eq!(field(image, "name").as_str(), Some("Im0"));
    let api::OmniValue::Array(matrix) = field(image, "matrix") else {
        panic!("missing image matrix")
    };
    assert_eq!(matrix[0], api::OmniValue::Float(120.0));
    assert_eq!(matrix[3], api::OmniValue::Float(33.0));
}

#[test]
fn layout_tracks_inherited_boxes_and_affine_origins_without_guessing_advances() {
    use std::fmt::Write;
    let stream = "q 1 0 0 1 10 20 cm 2 0 0 3 0 0 cm BT 1 0 0 1 -4.5 7 Tm (A) Tj (B) Tj 1 -2 TD (C) Tj T* (D) Tj ET Q BT 1 0 0 1 15 21 Tm (E) Tj ET";
    let content = format!(
        "<< /Length {} >>\nstream\n{stream}\nendstream",
        stream.len()
    );
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Count 1 /Kids [3 0 R] /MediaBox [-5.5 -2 100.5 200] >>",
        "<< /Type /Page /Parent 2 0 R /Contents 4 0 R >>",
        &content,
    ];
    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (i, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        writeln!(pdf, "{} 0 obj\n{object}\nendobj", i + 1).unwrap();
    }
    let xref = pdf.len();
    pdf.push_str("xref\n0 5\n0000000000 65535 f \n");
    for offset in offsets {
        writeln!(pdf, "{offset:010} 00000 n ").unwrap();
    }
    write!(
        pdf,
        "trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n"
    )
    .unwrap();
    let value = api::read_pdf_layout(pdf.as_bytes()).unwrap();
    let page = &field(&value, "pages").as_array().unwrap()[0];
    assert_eq!(
        field(page, "media_box"),
        &coords(&[-5.5, -2.0, 100.5, 200.0])
    );
    let runs = field(page, "text_runs").as_array().unwrap();
    assert_eq!(runs.len(), 5);
    assert_eq!(field(&runs[0], "origin"), &coords(&[1.0, 41.0]));
    assert_eq!(field(&runs[1], "origin"), &api::OmniValue::Null);
    assert_eq!(field(&runs[2], "origin"), &coords(&[3.0, 35.0]));
    assert_eq!(field(&runs[3], "origin"), &coords(&[3.0, 29.0]));
    assert_eq!(field(&runs[4], "origin"), &coords(&[15.0, 21.0]));
}
