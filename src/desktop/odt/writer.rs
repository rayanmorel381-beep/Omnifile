use std::fmt::Write;

use crate::{
    core::omni::{errors::ConvertError, value::OmniValue},
    desktop::zip::write_stored_zip,
};

use super::{
    value::{Budget, MAX_BLOCKS, MIME, bad},
    write_table::table,
    write_text::{check_size, spans, style_definitions, text},
    xml::field,
};

const CONTENT_OPEN: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>",
    "<office:document-content office:version=\"1.3\"",
    " xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\"",
    " xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\"",
    " xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\"",
    " xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\"",
    " xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\">"
);

/// Encodes document blocks or plain text as an OpenDocument 1.3 package.
pub(crate) fn write(value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    let mut out = CONTENT_OPEN.to_owned();
    style_definitions(&mut out);
    out.push_str("<office:body><office:text>");
    let mut budget = Budget::default();
    if let Some(blocks) = field(value, "blocks").or_else(|| value.as_array().map(|_| value)) {
        let blocks = blocks
            .as_array()
            .ok_or_else(|| bad("blocks must be an array"))?;
        if blocks.len() > MAX_BLOCKS {
            return Err(bad("document has too many blocks"));
        }
        for (i, block) in blocks.iter().enumerate() {
            write_block(&mut out, block, i + 1, &mut budget)?;
        }
    } else if let Some((head, rows)) = value.as_table() {
        let header: Vec<_> = head.iter().cloned().map(OmniValue::String).collect();
        let rows: Vec<_> = std::iter::once(header.as_slice())
            .chain(rows.iter().map(Vec::as_slice))
            .collect();
        table(&mut out, &rows, 1, &mut budget)?;
    } else if let Some(body) = value
        .as_str()
        .or_else(|| field(value, "text").and_then(OmniValue::as_str))
    {
        for (i, line) in body.split('\n').enumerate() {
            if i >= MAX_BLOCKS {
                return Err(bad("document has too many paragraphs"));
            }
            paragraph(
                &mut out,
                None,
                line.trim_end_matches('\r'),
                None,
                &mut budget,
            )?;
        }
    } else {
        return Err(bad("expected document blocks, a table or text"));
    }
    out.push_str("</office:text></office:body></office:document-content>");
    check_size(&out)?;
    let manifest = format!(
        concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>",
            "<manifest:manifest manifest:version=\"1.3\" xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\">",
            "<manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{}\" manifest:version=\"1.3\"/>",
            "<manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/>",
            "</manifest:manifest>"
        ),
        MIME
    );
    Ok(write_stored_zip(&[
        ("mimetype", MIME.as_bytes()),
        ("content.xml", out.as_bytes()),
        ("META-INF/manifest.xml", manifest.as_bytes()),
    ])?)
}

fn write_block(
    out: &mut String,
    block: &OmniValue,
    ordinal: usize,
    budget: &mut Budget,
) -> Result<(), ConvertError> {
    if let Some(text) = block.as_str() {
        return paragraph(out, None, text, None, budget);
    }
    let kind = field(block, "@type")
        .and_then(OmniValue::as_str)
        .unwrap_or("paragraph");
    if kind == "table" {
        let rows: Vec<_> = field(block, "rows")
            .and_then(OmniValue::as_array)
            .ok_or_else(|| bad("table requires rows"))?
            .iter()
            .map(|r| {
                r.as_array()
                    .ok_or_else(|| bad("table row must be an array"))
            })
            .collect::<Result<_, _>>()?;
        return table(out, &rows, ordinal, budget);
    }
    let level = match kind {
        "heading" => {
            let level = field(block, "level")
                .and_then(OmniValue::as_integer)
                .unwrap_or(1);
            if !(1..=255).contains(&level) {
                return Err(bad("heading level is out of range"));
            }
            Some(level)
        }
        "paragraph" | "list_item" => None,
        _ => return Err(bad("unsupported document block")),
    };
    let body = field(block, "text")
        .and_then(OmniValue::as_str)
        .unwrap_or_default();
    let runs = field(block, "spans").and_then(OmniValue::as_array);
    paragraph(out, level, body, runs, budget)
}

fn paragraph(
    out: &mut String,
    level: Option<i64>,
    value: &str,
    runs: Option<&[OmniValue]>,
    budget: &mut Budget,
) -> Result<(), ConvertError> {
    if let Some(level) = level {
        write!(out, "<text:h text:outline-level=\"{level}\">").expect("writing to a String");
    } else {
        out.push_str("<text:p>");
    }
    if let Some(runs) = runs.filter(|r| !r.is_empty()) {
        spans(out, runs, budget)?;
    } else {
        budget.text(value.len())?;
        text(out, value)?;
    }
    out.push_str(if level.is_some() {
        "</text:h>"
    } else {
        "</text:p>"
    });
    check_size(out)
}
