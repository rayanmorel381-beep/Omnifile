use super::super::serialize::letter_box;
use crate::desktop::pdf::layout::text::{ROWS_PER_PAGE, TextFace, symbol_lines};
use std::fmt::Write;

use super::super::text::{push_object, push_xref};
use super::font;
pub(in crate::desktop::pdf) fn write(text: &str) -> Result<String, char> {
    let lines = symbol_lines(text)?;
    let pages = lines.len().div_ceil(ROWS_PER_PAGE).max(1);
    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    let page_box = letter_box();
    push_object(&mut pdf, &mut offsets, "<< /Type /Catalog /Pages 2 0 R >>");
    let mut kids = String::new();
    for i in 0..pages {
        write!(kids, "{} 0 R ", 3 + 2 * i).unwrap();
    }
    push_object(
        &mut pdf,
        &mut offsets,
        &format!("<< /Type /Pages /Count {pages} /Kids [{kids}] >>"),
    );
    let latin = 3 + 2 * pages;
    let symbols = latin + 1;
    for (i, rows) in lines.chunks(ROWS_PER_PAGE).enumerate() {
        let content = 4 + 2 * i;
        push_object(
            &mut pdf,
            &mut offsets,
            &format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox {page_box} /Contents {content} 0 R
               /Resources << /Font << /F1 {latin} 0 R /F2 {symbols} 0 R >> >> >>"
            ),
        );
        font::push_stream(&mut pdf, &mut offsets, &stream(rows));
    }
    push_object(
        &mut pdf,
        &mut offsets,
        "<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>",
    );
    font::write(&mut pdf, &mut offsets);
    push_xref(&mut pdf, &offsets);
    Ok(pdf)
}

fn stream(rows: &[Vec<(TextFace, u8)>]) -> String {
    let mut out = String::from("BT\n14 TL\n72 720 Td\n");
    for (i, row) in rows.iter().enumerate() {
        if i != 0 {
            out.push_str("T*\n");
        }
        for run in row.chunk_by(|a, b| a.0 == b.0) {
            out.push_str(if run[0].0 == TextFace::Text {
                "/F1 11 Tf\n<"
            } else {
                "/F2 11 Tf\n<"
            });
            for &(_, byte) in run {
                write!(out, "{byte:02X}").unwrap();
            }
            out.push_str("> Tj\n");
        }
    }
    out.push_str("ET\n");
    out
}
