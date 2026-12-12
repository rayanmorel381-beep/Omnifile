#![cfg(feature = "pdf")]

use omnifile::api::{Format, convert, parse_pdf};
use std::fmt::Write as _;

fn object(pdf: &mut String, id: usize, body: &str) -> usize {
    let start = pdf.len();
    writeln!(pdf, "{id} 0 obj\n{body}\nendobj").unwrap();
    start
}

fn stream(text: &str) -> String {
    format!("<< /Length {} >>\nstream\n{text}\nendstream", text.len())
}

fn finish(pdf: &mut String, offsets: &[usize]) {
    let xref = pdf.len();
    writeln!(pdf, "xref\n0 {}\n0000000000 65535 f ", offsets.len() + 1).unwrap();
    for start in offsets {
        writeln!(pdf, "{start:010} 00000 n ").unwrap();
    }
    writeln!(
        pdf,
        "trailer\n<< /Root 1 0 R /Size {} >>\nstartxref\n{xref}\n%%EOF",
        offsets.len() + 1
    )
    .unwrap();
}

fn read(pdf: &[u8], count: usize) -> String {
    assert_eq!(parse_pdf(pdf).unwrap().page_count(), count);
    String::from_utf8(convert(Format::Pdf, Format::Json, pdf).unwrap()).unwrap()
}

#[test]
fn counts_pages_stored_in_an_object_stream() {
    let mut pdf = String::from("%PDF-1.5\n");
    let text = "BT /F1 12 Tf <436f6d70726573736564> Tj ET";
    let content = object(
        &mut pdf,
        4,
        &format!("<< /Length 6 0 R >>\nstream\n{text}\nendstream"),
    );
    let mut body = String::new();
    let mut head = String::new();
    for (id, value) in [
        (1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()),
        (2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned()),
        (
            3,
            "<< /Type /Page /Parent 2 0 R /Contents 4 0 R >>".to_owned(),
        ),
        (6, text.len().to_string()),
    ] {
        write!(head, "{id} {} ", body.len()).unwrap();
        writeln!(body, "{value}").unwrap();
    }
    let packed = object(
        &mut pdf,
        5,
        &format!(
            "<< /Type /ObjStm /N 4 /First {} /Length {} >>\nstream\n{head}{body}endstream",
            head.len(),
            head.len() + body.len(),
        ),
    );
    let xref = pdf.len();
    let mut pdf = pdf.into_bytes();
    pdf.extend_from_slice(
        b"7 0 obj\n<< /Type /XRef /Size 8 /W [1 2 1] /Root 1 0 R /Length 32 >>\nstream\n",
    );
    for (kind, slot, gen_or_index) in [
        (0, 0, 255),
        (2, 5, 0),
        (2, 5, 1),
        (2, 5, 2),
        (1, content, 0),
        (1, packed, 0),
        (2, 5, 3),
        (1, xref, 0),
    ] {
        let bytes = u16::try_from(slot).unwrap().to_be_bytes();
        pdf.extend_from_slice(&[kind, bytes[0], bytes[1], gen_or_index]);
    }
    pdf.extend_from_slice(format!("\nendstream\nendobj\nstartxref\n{xref}\n%%EOF\n").as_bytes());
    let output = read(&pdf, 1);
    assert!(output.contains("\"text\":\"Compressed\""), "{output}");
}

#[test]
fn decodes_the_same_stream_with_each_pages_font() {
    let mut pdf = String::from("%PDF-1.7\n");
    let mut offsets = Vec::new();
    for (index, body) in [
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [4 0 R 3 0 R] /Count 2 /Resources << /Font << /F1 6 0 R >> >> >>".into(),
        "<< /Type /Page /Parent 2 0 R /Contents 5 0 R /Resources << /Font << /F1 7 0 R >> >> >>".into(),
        "<< /Type /Page /Parent 2 0 R /Contents 5 0 R >>".into(),
        stream("BT /F1 12 Tf <414243> Tj ET"),
        "<< /Type /Font /ToUnicode 8 0 R >>".into(),
        "<< /Type /Font /ToUnicode 9 0 R >>".into(),
        stream("1 begincodespacerange <00> <FF> endcodespacerange\n1 beginbfchar <41> <00C9> endbfchar\n1 beginbfrange <42> <43> <0061> endbfrange"),
        stream("1 begincodespacerange <00> <FF> endcodespacerange\n1 beginbfchar <41> <4E2D> endbfchar\n1 beginbfrange <42> <43> [<D83DDE00> <00660069>] endbfrange"),
    ].iter().enumerate() {
        offsets.push(object(&mut pdf, index + 1, body));
    }
    finish(&mut pdf, &offsets);
    let output = read(pdf.as_bytes(), 2);
    assert!(output.contains("\"text\":\"Éab 中😀fi\""), "{output}");
}

#[test]
fn follows_incremental_references_without_releasing_stale_text() {
    let mut pdf = omnifile::desktop::pdf::writer::write_pdf("stale");
    let old = pdf
        .rsplit_once("startxref\n")
        .unwrap()
        .1
        .lines()
        .next()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let update = object(&mut pdf, 4, &stream("BT /F1 11 Tf (active) Tj ET"));
    let xref = pdf.len();
    writeln!(pdf, "xref\n4 1\n{update:010} 00000 n \ntrailer\n<< /Prev {old} /Size 6 >>\nstartxref\n{xref}\n%%EOF").unwrap();
    let output = read(pdf.as_bytes(), 1);
    assert!(
        output.contains("\"text\":\"active\"") && !output.contains("stale"),
        "{output}"
    );

    let broken = pdf.replace(&format!("/Prev {old}"), &format!("/Prev {xref}"));
    assert!(parse_pdf(broken.as_bytes()).is_err());
    let limited = omnifile::desktop::pdf::parser::PdfParser::new(pdf.as_bytes())
        .limits(omnifile::desktop::pdf::parser::PdfLimits { max_objects: 2 });
    assert_eq!(
        limited.parse().unwrap_err().kind,
        omnifile::desktop::pdf::PdfErrorKind::MaxObjectsExceeded
    );
}

#[test]
fn decodes_flate_page_text() {
    let compressed = [
        0x78, 0x9C, 0x73, 0x0A, 0xE1, 0xD2, 0x77, 0x33, 0x54, 0x30, 0x34, 0x52, 0x08, 0x49, 0xE3,
        0x32, 0x37, 0x52, 0x30, 0x37, 0x32, 0x50, 0x08, 0x49, 0xE1, 0xD2, 0xF0, 0x48, 0xCD, 0xC9,
        0xC9, 0x57, 0x70, 0xCB, 0x49, 0x2C, 0x49, 0xD5, 0x54, 0x08, 0xC9, 0xE2, 0x72, 0x0D, 0x01,
        0x00, 0xCE, 0x5C, 0x0A, 0x84,
    ];
    let mut pdf = String::from("%PDF-1.4\n");
    let root = object(&mut pdf, 1, "<< /Type /Catalog /Pages 2 0 R >>");
    let tree = object(&mut pdf, 2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
    let page = object(
        &mut pdf,
        3,
        "<< /Type /Page /Parent 2 0 R /Contents 4 0 R >>",
    );
    let content = pdf.len();
    writeln!(
        pdf,
        "4 0 obj\n<< /Length {} /Filter /FlateDecode >>\nstream",
        compressed.len()
    )
    .unwrap();
    let mut pdf = pdf.into_bytes();
    pdf.extend_from_slice(&compressed);
    pdf.extend_from_slice(b"\nendstream\nendobj\n");
    let mut trailer = String::new();
    finish(&mut trailer, &[root, tree, page, content]);
    pdf.extend_from_slice(
        trailer
            .replace("startxref\n0", &format!("startxref\n{}", pdf.len()))
            .as_bytes(),
    );
    assert!(read(&pdf, 1).contains("\"text\":\"Hello Flate\""));
}
