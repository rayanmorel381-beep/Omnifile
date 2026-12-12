//! CSV writer helpers for serializing tabular data.

/// Serializes a header row and string rows into CSV text.
pub fn write_csv(header: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    for (i, h) in header.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        push_csv_field(&mut out, h);
    }
    for row in rows {
        out.push('\n');
        for (i, field) in row.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            push_csv_field(&mut out, field);
        }
    }
    out
}

/// Appends a single field, escaping record separators, commas and quotes.
pub fn push_csv_field(out: &mut String, field: &str) {
    if field.contains([',', '"', '\n', '\r']) {
        out.push('"');
        for c in field.chars() {
            if c == '"' {
                out.push('"');
            }
            out.push(c);
        }
        out.push('"');
    } else {
        out.push_str(field);
    }
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::renderer::compact_string;
use crate::core::omni::value::OmniValue;

pub(crate) fn write_csv_omni(value: &OmniValue) -> Result<String, ConvertError> {
    match value {
        OmniValue::Table { headers, rows } => {
            let header_refs: Vec<&str> = headers.iter().map(|s| s.as_str()).collect();
            let str_rows: Vec<Vec<String>> = rows
                .iter()
                .map(|row| row.iter().map(compact_string).collect())
                .collect();
            let out = crate::desktop::csv::writer::write_csv(&header_refs, &str_rows);
            crate::desktop::csv::validate_csv(out.as_bytes())
                .map_err(|e| ConvertError::parse(format!("{:?}", e.kind)))?;
            Ok(out)
        }
        OmniValue::Array(items) => {
            if items.is_empty() {
                return Ok(String::new());
            }
            let headers = collect_csv_headers(items);
            let str_rows: Vec<Vec<String>> = items
                .iter()
                .map(|item| {
                    if let OmniValue::Map(entries) = item {
                        headers
                            .iter()
                            .map(|header| {
                                entries
                                    .iter()
                                    .find(|(key, _)| key == header)
                                    .map(|(_, entry)| compact_string(entry))
                                    .unwrap_or_default()
                            })
                            .collect()
                    } else {
                        vec![compact_string(item)]
                    }
                })
                .collect();
            let header_refs: Vec<&str> = headers.iter().map(|s| s.as_str()).collect();
            let out = crate::desktop::csv::writer::write_csv(&header_refs, &str_rows);
            crate::desktop::csv::validate_csv(out.as_bytes())
                .map_err(|e| ConvertError::parse(format!("{:?}", e.kind)))?;
            Ok(out)
        }
        _ => Err(ConvertError::structure(
            "CSV requires a Table or Array of Maps",
        )),
    }
}

fn collect_csv_headers(items: &[OmniValue]) -> Vec<String> {
    let mut headers = Vec::new();
    for item in items {
        if let OmniValue::Map(entries) = item {
            for (key, _) in entries {
                if !headers.contains(key) {
                    headers.push(key.clone());
                }
            }
        }
    }
    headers.sort();
    headers.dedup();
    headers
}
