use super::{
    input::{Row, Sheet},
    text::{spreadsheet_text, valid_xml, xml_escape},
    value::{MAX_PART_BYTES, SPREADSHEET_NS, bad, get},
    writer::XML,
};
use crate::core::omni::{errors::ConvertError, value::OmniValue as Value};
use std::fmt::Write as _;

pub(super) fn worksheet(sheet: &Sheet<'_>) -> Result<String, ConvertError> {
    let mut out = format!(
        "{XML}<worksheet xmlns=\"{}\"><sheetData>",
        SPREADSHEET_NS[0]
    );
    for (i, row) in sheet.rows.iter().enumerate() {
        let r = i + 1;
        write!(out, "<row r=\"{r}\">").unwrap();
        match row {
            Row::Headers(headers) => {
                for (j, text) in headers.iter().enumerate() {
                    string_cell(&mut out, &address(r, j + 1), text)?;
                }
            }
            Row::Cells(cells) => {
                for (j, value) in cells.iter().enumerate() {
                    let pos = address(r, j + 1);
                    match value {
                        Value::String(text) => string_cell(&mut out, &pos, text)?,
                        Value::Map(_) if get(value, "formula").is_some() => {
                            formula_cell(&mut out, &pos, value)?
                        }
                        other => scalar_cell(&mut out, &pos, other, None)?,
                    }
                }
            }
        }
        out.push_str("</row>");
        check(&out)?;
    }
    out.push_str("</sheetData></worksheet>");
    check(&out)?;
    Ok(out)
}

fn check(out: &str) -> Result<(), ConvertError> {
    if out.len() > MAX_PART_BYTES {
        return Err(bad("worksheet XML exceeds its byte budget"));
    }
    Ok(())
}

fn address(row: usize, mut col: usize) -> String {
    let mut letters = [0; 3];
    let mut i = letters.len();
    while col != 0 {
        i -= 1;
        col -= 1;
        letters[i] = b'A' + (col % 26) as u8;
        col /= 26;
    }
    format!("{}{row}", std::str::from_utf8(&letters[i..]).unwrap())
}

fn check_string(text: &str) -> Result<(), ConvertError> {
    if text.encode_utf16().take(32_768).count() > 32_767 {
        return Err(bad("cell string exceeds Excel's length limit"));
    }
    Ok(())
}

fn string_cell(out: &mut String, pos: &str, text: &str) -> Result<(), ConvertError> {
    check_string(text)?;
    write!(
        out,
        "<c r=\"{pos}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">"
    )
    .unwrap();
    spreadsheet_text(out, text);
    out.push_str("</t></is></c>");
    check(out)
}

fn formula_cell(out: &mut String, pos: &str, source: &Value) -> Result<(), ConvertError> {
    let raw = get(source, "formula")
        .and_then(Value::as_str)
        .ok_or_else(|| bad("formula must be text"))?;
    let formula = raw.strip_prefix('=').unwrap_or(raw);
    if formula.trim().is_empty()
        || formula.len() > 32_768
        || !valid_xml(formula)
        || formula.starts_with("of:=")
        || formula.contains("[.")
    {
        return Err(bad("empty, oversized or non-SpreadsheetML formula"));
    }
    scalar_cell(
        out,
        pos,
        get(source, "value").unwrap_or(&Value::Null),
        Some(formula),
    )
}

fn scalar_cell(
    out: &mut String,
    pos: &str,
    cell: &Value,
    formula: Option<&str>,
) -> Result<(), ConvertError> {
    let (kind, raw) = match cell {
        Value::Null => ("n", None),
        Value::Bool(v) => ("b", Some(if *v { "1".into() } else { "0".into() })),
        Value::Integer(v) => ("n", Some(v.to_string())),
        Value::Float(v) if v.is_finite() => ("n", Some(format!("{v:?}"))),
        Value::String(v) => {
            check_string(v)?;
            ("str", Some(v.clone()))
        }
        Value::Map(_) => {
            if let Some(v) = get(cell, "error").and_then(Value::as_str) {
                if !v.starts_with('#')
                    || v.contains(char::is_whitespace)
                    || v.len() > 64
                    || !valid_xml(v)
                {
                    return Err(bad("invalid spreadsheet error value"));
                }
                ("e", Some(v.into()))
            } else if let Some(v) = get(cell, "date").and_then(Value::as_str) {
                if v.is_empty() || v.len() > 64 || !valid_xml(v) {
                    return Err(bad("invalid spreadsheet date value"));
                }
                ("d", Some(v.into()))
            } else {
                return Err(bad("unsupported cell object"));
            }
        }
        _ => return Err(bad("unsupported cell value")),
    };
    write!(out, "<c r=\"{pos}\" t=\"{kind}\">").unwrap();
    if let Some(f) = formula {
        out.push_str("<f>");
        xml_escape(out, f);
        out.push_str("</f>");
    }
    if let Some(raw) = raw {
        out.push_str("<v>");
        if kind == "str" {
            spreadsheet_text(out, &raw);
        } else {
            xml_escape(out, &raw);
        }
        out.push_str("</v>");
    }
    out.push_str("</c>");
    check(out)
}
