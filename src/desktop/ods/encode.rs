use super::{
    formula::write_formula,
    value::{MAX_CELL_TEXT, bad, field},
};
use crate::api::{ConvertError, OmniValue};
use std::fmt::Write as _;

pub(super) fn cell(value: &OmniValue, out: &mut String) -> Result<(), ConvertError> {
    let (value, formula) = if let Some(formula) = field(value, "formula") {
        let formula = formula
            .as_str()
            .ok_or_else(|| bad("formula must be text"))?;
        let native = field(value, "odf_formula")
            .map(|v| v.as_str().ok_or_else(|| bad("odf_formula must be text")))
            .transpose()?;
        (
            field(value, "value").unwrap_or(&OmniValue::Null),
            Some(write_formula(formula, native)?),
        )
    } else {
        (value, None)
    };
    out.push_str("<table:table-cell");
    if let Some(formula) = formula {
        attr(out, "table:formula", &formula)?;
    }
    match value {
        OmniValue::Null => out.push_str("/>"),
        OmniValue::Bool(b) => {
            attr(out, "table:style-name", "odsBool")?;
            out.push_str(if *b {
                " office:value-type=\"boolean\" office:boolean-value=\"true\"/>"
            } else {
                " office:value-type=\"boolean\" office:boolean-value=\"false\"/>"
            });
        }
        OmniValue::Integer(_) | OmniValue::Float(_) => {
            attr(out, "office:value-type", "float")?;
            attr(out, "office:value", &number(value)?)?;
            out.push_str("/>");
        }
        OmniValue::String(text) => string_cell(out, text)?,
        OmniValue::Map(_) => typed_cell(out, value)?,
        _ => return Err(bad("unsupported cell value")),
    }
    Ok(())
}

fn number(value: &OmniValue) -> Result<String, ConvertError> {
    match value {
        OmniValue::Integer(n) => Ok(n.to_string()),
        OmniValue::Float(n) if n.is_finite() => Ok(format!("{n:?}")),
        _ => Err(bad("invalid or non-finite numeric cell")),
    }
}

fn typed_cell(out: &mut String, cell: &OmniValue) -> Result<(), ConvertError> {
    let kind = field(cell, "type")
        .and_then(OmniValue::as_str)
        .ok_or_else(|| bad("expected cell type"))?;
    let value = field(cell, "value").ok_or_else(|| bad("expected typed cell value"))?;
    if let Some(style) = match kind {
        "date" => Some("odsDate"),
        "time" => Some("odsTime"),
        "percentage" => Some("odsPercent"),
        _ => None,
    } {
        attr(out, "table:style-name", style)?;
    }
    attr(out, "office:value-type", kind)?;
    match kind {
        "currency" | "percentage" => {
            attr(out, "office:value", &number(value)?)?;
            if kind == "currency" {
                let code = field(cell, "currency")
                    .and_then(OmniValue::as_str)
                    .filter(|s| !s.is_empty() && s.len() <= 16)
                    .ok_or_else(|| bad("invalid currency code"))?;
                attr(out, "office:currency", code)?;
            }
        }
        "date" | "time" => {
            let raw = value
                .as_str()
                .filter(|s| !s.is_empty() && s.len() <= 256)
                .ok_or_else(|| bad("date/time cells require a lexical value"))?;
            attr(
                out,
                if kind == "date" {
                    "office:date-value"
                } else {
                    "office:time-value"
                },
                raw,
            )?;
        }
        _ => return Err(bad("unsupported typed cell")),
    }
    out.push_str("/>");
    Ok(())
}

fn string_cell(out: &mut String, text: &str) -> Result<(), ConvertError> {
    if text.len() > MAX_CELL_TEXT {
        return Err(bad("individual cell text limit exceeded"));
    }
    out.push_str(" office:value-type=\"string\"><text:p>");
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            ' ' => {
                let mut n = 1;
                while chars.next_if_eq(&' ').is_some() {
                    n += 1;
                }
                if n == 1 {
                    out.push_str("<text:s/>");
                } else {
                    write!(out, "<text:s text:c=\"{n}\"/>").unwrap();
                }
            }
            '\t' => out.push_str("<text:tab/>"),
            '\n' => out.push_str("<text:line-break/>"),
            _ => escape(out, c)?,
        }
    }
    out.push_str("</text:p></table:table-cell>");
    Ok(())
}

pub(super) fn attr(out: &mut String, name: &str, value: &str) -> Result<(), ConvertError> {
    write!(out, " {name}=\"").unwrap();
    for c in value.chars() {
        escape(out, c)?;
    }
    out.push('"');
    Ok(())
}

fn escape(out: &mut String, ch: char) -> Result<(), ConvertError> {
    match ch {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        '"' => out.push_str("&quot;"),
        '\r' => out.push_str("&#13;"),
        '\t' => out.push_str("&#9;"),
        '\n' => out.push_str("&#10;"),
        '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}' => {
            out.push(ch)
        }
        _ => return Err(bad("character cannot be represented in XML")),
    }
    Ok(())
}
