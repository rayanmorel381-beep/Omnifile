use super::{
    formula,
    value::{MAX_CELL_TEXT, bad, field_pair, text},
    xml::{Element, OFFICE, TABLE, TEXT},
};
use crate::api::{ConvertError, OmniValue};

pub(super) fn read_cell(cell: &Element) -> Result<OmniValue, ConvertError> {
    let cached = match cell.attr(OFFICE, "value-type").unwrap_or("") {
        "float" => number(required(cell, "value")?)?,
        "currency" | "percentage" => {
            let kind = required(cell, "value-type")?;
            let mut fields = vec![
                field_pair("type", text(kind)),
                field_pair("value", number(required(cell, "value")?)?),
            ];
            if kind == "currency" {
                fields.push(field_pair("currency", text(required(cell, "currency")?)));
            }
            OmniValue::Map(fields)
        }
        "boolean" => match required(cell, "boolean-value")? {
            "true" | "1" => OmniValue::Bool(true),
            "false" | "0" => OmniValue::Bool(false),
            _ => return Err(bad("invalid boolean")),
        },
        "date" | "time" => {
            let kind = required(cell, "value-type")?;
            let attr = if kind == "date" {
                "date-value"
            } else {
                "time-value"
            };
            let raw = required(cell, attr)?;
            OmniValue::Map(vec![
                field_pair("type", text(kind)),
                field_pair("value", text(raw)),
            ])
        }
        "string" => match cell.attr(OFFICE, "string-value") {
            Some(string) => text(string),
            None => text(paragraphs(cell)?),
        },
        "void" => OmniValue::Null,
        "" => match paragraphs(cell)? {
            s if s.is_empty() => OmniValue::Null,
            s => text(s),
        },
        kind => return Err(bad(format!("unsupported cell value type {kind:?}"))),
    };
    if super::value::text_size(&cached) > MAX_CELL_TEXT {
        return Err(bad("individual cell text limit exceeded"));
    }
    match cell.attr(TABLE, "formula") {
        Some(raw) => formula::read_formula(cell, raw, cached),
        None => Ok(cached),
    }
}

fn required<'a>(cell: &Element<'a>, name: &str) -> Result<&'a str, ConvertError> {
    cell.attr(OFFICE, name)
        .ok_or_else(|| bad(format!("missing office:{name}")))
}

fn number(raw: &str) -> Result<OmniValue, ConvertError> {
    if let Ok(value) = raw.parse::<i64>() {
        return Ok(OmniValue::Integer(value));
    }
    raw.parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .map(OmniValue::Float)
        .ok_or_else(|| bad("invalid or non-finite numeric cell"))
}

fn paragraphs(cell: &Element) -> Result<String, ConvertError> {
    let mut out = String::new();
    for (i, node) in cell
        .children()
        .filter(|n| n.is(TEXT, "p") || n.is(TEXT, "h"))
        .enumerate()
    {
        if i > 0 {
            out.push('\n');
        }
        append_text(&node, &mut out)?;
    }
    Ok(out)
}

fn append_text(node: &Element, out: &mut String) -> Result<(), ConvertError> {
    for value in node.raw_children() {
        if let Some(raw) = value.as_str() {
            if out.len() + raw.len() > MAX_CELL_TEXT {
                return Err(bad("cell text limit exceeded"));
            }
            out.push_str(raw);
        } else if let Some(n) = node.element(value) {
            if n.is(TEXT, "s") {
                let count = n
                    .attr(TEXT, "c")
                    .unwrap_or("1")
                    .parse::<usize>()
                    .ok()
                    .filter(|n| (1..=MAX_CELL_TEXT).contains(n))
                    .ok_or_else(|| bad("invalid text space count"))?;
                if out.len() + count > MAX_CELL_TEXT {
                    return Err(bad("cell text limit exceeded"));
                }
                out.extend(std::iter::repeat_n(' ', count));
            } else if n.is(TEXT, "tab") {
                out.push('\t');
            } else if n.is(TEXT, "line-break") {
                out.push('\n');
            } else if !n.is(OFFICE, "annotation") && !n.is(TEXT, "note") {
                append_text(&n, out)?;
            }
        }
        if out.len() > MAX_CELL_TEXT {
            return Err(bad("cell text limit exceeded"));
        }
    }
    Ok(())
}
