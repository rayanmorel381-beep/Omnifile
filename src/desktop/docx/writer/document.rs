use crate::api::{ConvertError, OmniValue, compact_string};

use super::super::{
    value::{Budget, MAX_XML, invalid},
    xml::field,
};

use super::{
    package,
    text::{paragraph, table},
};

pub(crate) fn write(value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    let mut payload = String::new();
    let mut budget = Budget::new();
    if let Some(blocks) = field(value, "blocks") {
        let blocks = blocks
            .as_array()
            .ok_or_else(|| invalid("blocks must be an array"))?;
        for block in blocks {
            render(&mut payload, block, &mut budget, 0)?;
        }
    } else {
        render(&mut payload, value, &mut budget, 0)?;
    }
    if payload.is_empty() {
        payload.push_str("<w:p/>");
    }
    package::build(payload)
}

fn render(
    out: &mut String,
    value: &OmniValue,
    budget: &mut Budget,
    depth: usize,
) -> Result<(), ConvertError> {
    budget.block(depth)?;
    if out.len() > MAX_XML {
        return Err(invalid("document XML exceeds size limit"));
    }
    if let Some(array) = value.as_array() {
        for entry in array {
            render(out, entry, budget, depth + 1)?;
        }
        return Ok(());
    }
    if let Some((headers, rows)) = value.as_table() {
        let header = headers
            .iter()
            .cloned()
            .map(OmniValue::String)
            .collect::<Vec<_>>();
        let mut table_rows = Vec::with_capacity(rows.len() + 1);
        table_rows.push(header.as_slice());
        table_rows.extend(rows.iter().map(Vec::as_slice));
        return table(out, &table_rows, budget);
    }
    let kind = field(value, "@type").and_then(OmniValue::as_str);
    let plain = field(value, "text").and_then(OmniValue::as_str);
    match kind {
        Some("table") => {
            let rows = field(value, "rows")
                .and_then(OmniValue::as_array)
                .ok_or_else(|| invalid("table rows must be an array"))?;
            let rows: Vec<_> = rows
                .iter()
                .map(|row| {
                    row.as_array()
                        .ok_or_else(|| invalid("table row must be an array"))
                })
                .collect::<Result<_, _>>()?;
            table(out, &rows, budget)
        }
        Some("heading" | "paragraph" | "list_item") => {
            let level = match kind {
                Some("heading") => {
                    let level = field(value, "level")
                        .and_then(OmniValue::as_integer)
                        .unwrap_or(1);
                    if !(1..=9).contains(&level) {
                        return Err(invalid("invalid heading level"));
                    }
                    Some(level)
                }
                _ => None,
            };
            let spans = field(value, "spans")
                .map(|spans| {
                    spans
                        .as_array()
                        .ok_or_else(|| invalid("spans must be an array"))
                })
                .transpose()?;
            paragraph(out, plain.unwrap_or(""), level, spans)
        }
        Some("code_block") => paragraph(
            out,
            field(value, "content")
                .and_then(OmniValue::as_str)
                .unwrap_or(""),
            None,
            None,
        ),
        Some("thematic_break") => {
            out.push_str("<w:p><w:pPr><w:pBdr><w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"1\" w:color=\"auto\"/></w:pBdr></w:pPr></w:p>");
            Ok(())
        }
        Some("block_quote" | "list") => {
            let contents = field(
                value,
                if kind == Some("list") {
                    "items"
                } else {
                    "children"
                },
            )
            .ok_or_else(|| invalid("missing nested blocks"))?;
            render(out, contents, budget, depth + 1)
        }
        Some(_) if plain.is_none() => Err(invalid("unsupported document block")),
        _ => {
            let owned;
            let text = if let Some(text) = plain.or_else(|| value.as_str()) {
                text
            } else {
                owned = compact_string(value);
                owned.as_str()
            };
            for line in text.split('\n') {
                budget.block(depth)?;
                paragraph(out, line.strip_suffix('\r').unwrap_or(line), None, None)?;
            }
            Ok(())
        }
    }
}
