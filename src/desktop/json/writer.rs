//! JSON writer helpers and serializer-side node definitions.

use super::document::{self, Encode, Value};

/// Writer-side JSON node representation used by the serializer.
pub enum JsonNode<'a> {
    Null,
    Bool(bool),
    Number(f64),
    String(&'a str),
    Array(Vec<JsonNode<'a>>),
    Object(Vec<(&'a str, JsonNode<'a>)>),
}

/// Serializes a JSON writer node into canonical JSON text.
pub fn write_json(node: &JsonNode) -> String {
    let mut out = String::new();
    write_node(&mut out, node);
    out
}

fn write_node(out: &mut String, node: &JsonNode) {
    match node {
        JsonNode::Null => out.push_str("null"),
        JsonNode::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        JsonNode::Number(n) => {
            if n.is_finite() {
                out.push_str(&format!("{n}"));
            } else {
                out.push_str("null");
            }
        }
        JsonNode::String(s) => write_string(out, s),
        JsonNode::Array(items) => {
            out.push('[');
            let mut first = true;
            for item in items {
                if !first {
                    out.push(',');
                }
                write_node(out, item);
                first = false;
            }
            out.push(']');
        }
        JsonNode::Object(pairs) => {
            out.push('{');
            let mut first = true;
            for (key, val) in pairs {
                if !first {
                    out.push(',');
                }
                write_string(out, key);
                out.push(':');
                write_node(out, val);
                first = false;
            }
            out.push('}');
        }
    }
}

pub(super) fn write_string(out: &mut String, s: &str) {
    out.push('"');
    write_string_body(out, s);
    out.push('"');
}

pub(super) fn write_string_body(out: &mut String, s: &str) {
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
}

/// A borrowed field value for the structured JSON writer.
pub enum JsonVal<'a> {
    Str(&'a str),
    Num(f64),
    Int(i64),
    Bool(bool),
    Null,
    /// An already serialized JSON value. Invalid fragments are written as null.
    Raw(&'a str),
}

pub fn write_json_object(fields: &[(&str, JsonVal<'_>)]) -> String {
    let fields = fields
        .iter()
        .map(|(key, value)| ((*key).into(), value.encode()))
        .collect();
    Value::Object(fields).to_string()
}

/// Emits fields in caller order, one field per line.
pub fn write_json_object_pretty(fields: &[(&str, JsonVal<'_>)]) -> String {
    use std::fmt::Write;
    let mut out = String::from("{\n");
    for (index, (key, value)) in fields.iter().enumerate() {
        if index != 0 {
            out.push_str(",\n");
        }
        out.push_str("  ");
        write_string(&mut out, key);
        out.push_str(": ");
        write!(out, "{}", value.encode()).expect("writing to a String");
    }
    if !fields.is_empty() {
        out.push('\n');
    }
    out.push('}');
    out
}

pub fn write_json_array(items: &[String]) -> String {
    Value::Array(
        items
            .iter()
            .map(|item| document::from_str(item).unwrap_or(Value::Null))
            .collect(),
    )
    .to_string()
}

impl Encode for JsonVal<'_> {
    fn encode(&self) -> Value {
        match self {
            Self::Str(s) => s.encode(),
            Self::Num(n) => n.encode(),
            Self::Int(n) => n.encode(),
            Self::Bool(b) => b.encode(),
            Self::Null => Value::Null,
            Self::Raw(raw) => document::from_str(raw).unwrap_or(Value::Null),
        }
    }
}

/// Appends a string escaped for use between JSON quotes.
pub fn push_json_escaped(out: &mut String, text: &str) {
    write_string_body(out, text);
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::renderer::sorted_entries;
use crate::core::omni::value::OmniValue;

pub(crate) fn write_json_omni(value: &OmniValue) -> Result<String, ConvertError> {
    let node = omni_to_json(value);
    let out = crate::desktop::json::writer::write_json(&node);
    crate::desktop::json::validate_json(out.as_bytes())
        .map_err(|e| ConvertError::parse(format!("{:?}", e.kind)))?;
    Ok(out)
}

fn omni_to_json(value: &OmniValue) -> crate::desktop::json::writer::JsonNode<'_> {
    use crate::desktop::json::writer::JsonNode;

    match value {
        OmniValue::Null => JsonNode::Null,
        OmniValue::Bool(boolean) => JsonNode::Bool(*boolean),
        OmniValue::Integer(integer) => JsonNode::Number(*integer as f64),
        OmniValue::Float(float) => JsonNode::Number(*float),
        OmniValue::String(text) => JsonNode::String(text),
        OmniValue::Array(items) => JsonNode::Array(items.iter().map(omni_to_json).collect()),
        OmniValue::Map(entries) => JsonNode::Object(
            sorted_entries(entries)
                .into_iter()
                .map(|(key, entry)| (key.as_str(), omni_to_json(entry)))
                .collect(),
        ),
        OmniValue::Table { headers, rows } => JsonNode::Array(
            rows.iter()
                .map(|row| {
                    JsonNode::Object(
                        headers
                            .iter()
                            .zip(row.iter())
                            .map(|(header, entry)| (header.as_str(), omni_to_json(entry)))
                            .collect(),
                    )
                })
                .collect(),
        ),
    }
}
