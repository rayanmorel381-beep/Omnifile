use super::{
    text::{decode, rich_text},
    value::{MAX_COL, MAX_ROW, attr, bad, child, object, text},
};
use crate::core::omni::{errors::ConvertError, value::OmniValue as Value};

pub(super) fn coordinate(reference: &str) -> Option<(usize, usize)> {
    let split = reference.find(|c: char| !c.is_ascii_uppercase())?;
    if split == 0 || split > 3 {
        return None;
    }
    let col = reference[..split]
        .bytes()
        .fold(0usize, |n, b| n * 26 + usize::from(b - b'A' + 1));
    let remainder = &reference[split..];
    if remainder.starts_with('0') || !remainder.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let row: usize = remainder.parse().ok()?;
    (row <= MAX_ROW && col <= MAX_COL).then_some((row, col))
}

pub(super) fn read_cell(
    cell: &Value,
    strings: &[String],
    used_text: &usize,
    limit: usize,
) -> Result<Value, ConvertError> {
    let kind = attr(cell, "t").unwrap_or("n");
    let raw = child(cell, "v").map(text);
    let value = if kind == "inlineStr" {
        Value::String(
            child(cell, "is")
                .map(rich_text)
                .transpose()?
                .unwrap_or_default(),
        )
    } else if let Some(text) = raw {
        match kind {
            "n" if text.trim().is_empty() => Value::Null,
            "n" => number(text.trim())?,
            "s" => {
                let idx = text
                    .trim()
                    .parse::<usize>()
                    .map_err(|_| bad("invalid shared-string index"))?;
                let s = strings
                    .get(idx)
                    .ok_or_else(|| bad("shared-string index outside table"))?;
                if s.len() > limit.saturating_sub(*used_text) {
                    return Err(bad("expanded shared strings exceed text budget"));
                }
                Value::String(s.clone())
            }
            "b" => match text.trim() {
                "0" | "false" => Value::Bool(false),
                "1" | "true" => Value::Bool(true),
                _ => return Err(bad("invalid Boolean cell")),
            },
            "str" => Value::String(decode(&text)?),
            "e" => object([("error", Value::String(text))]),
            "d" => object([("date", Value::String(text))]),
            _ => return Err(bad("unsupported cell type")),
        }
    } else {
        Value::Null
    };
    if let Some(formula) = child(cell, "f") {
        if !matches!(attr(formula, "t"), None | Some("normal")) {
            return Err(bad(
                "shared, array or data-table formulas are not supported",
            ));
        }
        let formula = text(formula);
        if formula.trim().is_empty() {
            return Err(bad("empty formula"));
        }
        return Ok(object([
            ("formula", Value::String(formula)),
            ("value", value),
        ]));
    }
    Ok(value)
}

fn number(text: &str) -> Result<Value, ConvertError> {
    if let Ok(value) = text.parse::<i64>() {
        return Ok(Value::Integer(value));
    }
    let value: f64 = text.parse().map_err(|_| bad("invalid numeric cell"))?;
    if !value.is_finite() {
        return Err(bad("non-finite numeric cell"));
    }
    Ok(Value::Float(value))
}

pub(super) fn text_bytes(value: &Value) -> usize {
    match value {
        Value::String(s) => s.len(),
        Value::Map(fields) => fields.iter().map(|(_, v)| text_bytes(v)).sum(),
        _ => 0,
    }
}
