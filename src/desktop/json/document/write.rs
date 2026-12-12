use super::{Encode, Error, Value, read::invalid};
use std::fmt;

pub fn to_vec(value: &impl Encode) -> Result<Vec<u8>, Error> {
    output(value, false)
}

pub fn to_vec_pretty(value: &impl Encode) -> Result<Vec<u8>, Error> {
    output(value, true)
}

fn output(value: &impl Encode, pretty: bool) -> Result<Vec<u8>, Error> {
    let mut text = String::new();
    render(&mut text, &value.encode(), pretty, 0)
        .map_err(|_| invalid("invalid JSON number or excessive document nesting"))?;
    Ok(text.into_bytes())
}

impl fmt::Display for Value {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut text = String::new();
        render(&mut text, self, formatter.alternate(), 0)?;
        formatter.write_str(&text)
    }
}

fn quote(out: &mut String, text: &str) {
    out.push('"');
    super::super::writer::write_string_body(out, text);
    out.push('"');
}

fn indent(out: &mut String, pretty: bool, depth: usize) {
    if pretty {
        out.push('\n');
        out.extend(std::iter::repeat_n(' ', depth * 2));
    }
}

fn render(out: &mut String, value: &Value, pretty: bool, depth: usize) -> fmt::Result {
    if depth > 128 {
        return Err(fmt::Error);
    }
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(raw) => {
            let mut cursor = crate::desktop::json::lexer::Cursor::new(raw.as_bytes());
            crate::desktop::json::number::parse_number(&mut cursor).map_err(|_| fmt::Error)?;
            if cursor.position() != raw.len() {
                return Err(fmt::Error);
            }
            out.push_str(raw);
        }
        Value::String(s) => quote(out, s),
        Value::Array(values) => {
            out.push('[');
            for (i, entry) in values.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                indent(out, pretty, depth + 1);
                render(out, entry, pretty, depth + 1)?;
            }
            if !values.is_empty() {
                indent(out, pretty, depth);
            }
            out.push(']');
        }
        Value::Object(fields) => {
            out.push('{');
            for (i, (key, entry)) in fields.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                indent(out, pretty, depth + 1);
                quote(out, key);
                out.push(':');
                if pretty {
                    out.push(' ');
                }
                render(out, entry, pretty, depth + 1)?;
            }
            if !fields.is_empty() {
                indent(out, pretty, depth);
            }
            out.push('}');
        }
    }
    Ok(())
}
