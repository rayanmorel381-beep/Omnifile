use std::fmt::Write;

use crate::desktop::pdf::encoding::encode_win_ansi;

const COLUMNS: usize = 68;
const LINES_PER_PAGE: usize = 47;

pub fn write_pdf(text: &str) -> String {
    write_document(text, false).expect("lossy encoding accepts all characters")
}

pub(crate) fn write_pdf_checked(text: &str) -> Result<String, char> {
    write_document(text, true).or_else(|_| super::symbols::write(text))
}

fn write_document(text: &str, strict: bool) -> Result<String, char> {
    let lines = encode_lines(text, strict)?;
    let pages = lines.len().div_ceil(LINES_PER_PAGE).max(1);
    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();

    push_object(&mut pdf, &mut offsets, "<< /Type /Catalog /Pages 2 0 R >>");
    let mut tree = format!("<< /Type /Pages /Count {pages} /Kids [");
    for page in 0..pages {
        write!(tree, "{} 0 R ", 3 + page * 2).unwrap();
    }
    tree.push_str("] >>");
    push_object(&mut pdf, &mut offsets, &tree);

    let font_id = 3 + pages * 2;
    for page in 0..pages {
        let content_id = 4 + page * 2;
        let page_object = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] \
             /Contents {content_id} 0 R /Resources << /Font << /F1 {font_id} 0 R >> >> >>"
        );
        push_object(&mut pdf, &mut offsets, &page_object);
        let start = page * LINES_PER_PAGE;
        let end = (start + LINES_PER_PAGE).min(lines.len());
        let stream = content_stream(&lines[start..end]);
        let content = format!("<< /Length {} >>\nstream\n{stream}endstream", stream.len());
        push_object(&mut pdf, &mut offsets, &content);
    }
    push_object(
        &mut pdf,
        &mut offsets,
        "<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>",
    );
    push_xref(&mut pdf, &offsets);
    Ok(pdf)
}

pub(super) fn push_object(pdf: &mut String, offsets: &mut Vec<usize>, value: &str) {
    offsets.push(pdf.len());
    writeln!(pdf, "{} 0 obj\n{value}\nendobj", offsets.len()).unwrap();
}

pub(super) fn push_xref(pdf: &mut String, offsets: &[usize]) {
    let start = pdf.len();
    let size = offsets.len() + 1;
    write!(pdf, "xref\n0 {size}\n0000000000 65535 f \n").unwrap();
    for offset in offsets {
        writeln!(pdf, "{offset:010} 00000 n ").unwrap();
    }
    writeln!(
        pdf,
        "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF"
    )
    .unwrap();
}

fn encode_lines(text: &str, strict: bool) -> Result<Vec<Vec<u8>>, char> {
    let mut lines = Vec::new();
    for row in text.split('\n') {
        let mut encoded = Vec::new();
        for c in row.trim_end_matches('\r').chars() {
            if c == '\t' {
                let spaces = 4 - encoded.len() % 4;
                encoded.resize(encoded.len() + spaces, b' ');
            } else {
                let byte = match encode_win_ansi(c) {
                    Some(byte) => byte,
                    None if strict => return Err(c),
                    None => b'?',
                };
                encoded.push(byte);
            }
        }
        if encoded.is_empty() {
            lines.push(Vec::new());
        } else {
            lines.extend(encoded.chunks(COLUMNS).map(<[u8]>::to_vec));
        }
    }
    Ok(lines)
}

fn content_stream(lines: &[Vec<u8>]) -> String {
    let mut stream = String::from("BT\n/F1 11 Tf\n14 TL\n72 720 Td\n");
    for (index, line) in lines.iter().enumerate() {
        if index != 0 {
            stream.push_str("T*\n");
        }
        stream.push('(');
        for &byte in line {
            match byte {
                b'(' | b')' | b'\\' => {
                    stream.push('\\');
                    stream.push(char::from(byte));
                }
                b' '..=b'~' => stream.push(char::from(byte)),
                _ => write!(stream, "\\{byte:03o}").unwrap(),
            }
        }
        stream.push_str(") Tj\n");
    }
    stream.push_str("ET\n");
    stream
}

#[cfg(test)]
mod tests {
    use super::write_pdf;

    #[test]
    fn generated_pdf_has_consistent_xref_offsets() {
        let pdf = write_pdf("Hello PDF");
        assert!(pdf.starts_with("%PDF-1.4\n"));

        let startxref_tag = "startxref\n";
        let startxref_pos = pdf.rfind(startxref_tag).expect("missing startxref");
        let after = startxref_pos + startxref_tag.len();
        let end = pdf[after..]
            .find('\n')
            .map(|idx| after + idx)
            .expect("invalid startxref line");
        let xref_offset: usize = pdf[after..end]
            .trim()
            .parse()
            .expect("invalid startxref value");

        assert!(pdf[xref_offset..].starts_with("xref\n"));

        let xref_lines: Vec<&str> = pdf[xref_offset..].lines().collect();
        let first_object_line = xref_lines
            .iter()
            .position(|line| line.starts_with("0000000000 65535 f"))
            .expect("missing xref object 0")
            + 1;

        for obj_num in 1..=5 {
            let line = xref_lines[first_object_line + obj_num - 1];
            let offset_str = line
                .split_whitespace()
                .next()
                .expect("missing xref offset field");
            let offset: usize = offset_str.parse().expect("invalid xref offset");
            let marker = format!("{} 0 obj", obj_num);
            assert!(
                pdf[offset..].starts_with(&marker),
                "xref offset for object {obj_num} does not match"
            );
        }
    }
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::value::OmniValue;
use crate::core::omni::writter::compact_string;
use crate::core::omni::writter::sorted_entries;
pub(crate) fn write_pdf_omni(value: &OmniValue) -> Result<String, ConvertError> {
    crate::desktop::pdf::writer::write_pdf_checked(&omni_to_pdf_text(value)).map_err(|c| {
        ConvertError::structure(format!("PDF export cannot encode {c:?} with WinAnsi"))
    })
}

fn omni_to_pdf_text(value: &OmniValue) -> String {
    match value {
        OmniValue::Map(entries) => sorted_entries(entries)
            .into_iter()
            .map(|(key, entry)| format!("{key}: {}", omni_to_pdf_text(entry)))
            .collect::<Vec<_>>()
            .join("\n"),
        OmniValue::Table { headers, rows } => {
            let mut lines = Vec::with_capacity(rows.len() + 1);
            lines.push(headers.join("\t"));
            for row in rows {
                lines.push(
                    row.iter()
                        .map(omni_to_pdf_text)
                        .collect::<Vec<_>>()
                        .join("\t"),
                );
            }
            lines.join("\n")
        }
        OmniValue::Array(items) => items
            .iter()
            .map(omni_to_pdf_text)
            .collect::<Vec<_>>()
            .join("\n"),
        _ => compact_string(value),
    }
}
