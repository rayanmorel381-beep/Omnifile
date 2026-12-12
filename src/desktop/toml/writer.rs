//! TOML serialization helpers and writer-side node definitions.

/// Writer-side TOML node representation used by the serializer.
pub enum TomlNode<'a> {
    String(&'a str),
    Integer(i64),
    Float(f64),
    Bool(bool),
    Array(Vec<TomlNode<'a>>),
    Table(Vec<(&'a str, TomlNode<'a>)>),
}

/// Serializes a TOML table description into textual TOML.
pub fn write_toml(table: &[(&str, TomlNode)]) -> String {
    let mut out = String::new();
    write_table_entries(&mut out, table, &[]);
    out
}

fn is_array_of_tables(items: &[TomlNode]) -> bool {
    !items.is_empty() && items.iter().all(|i| matches!(i, TomlNode::Table(_)))
}

fn write_header_path(out: &mut String, prefix: &[&str], key: &str) {
    for (i, part) in prefix.iter().enumerate() {
        if i > 0 {
            out.push('.');
        }
        write_key(out, part);
    }
    if !prefix.is_empty() {
        out.push('.');
    }
    write_key(out, key);
}

fn write_table_entries<'a>(
    out: &mut String,
    entries: &[(&'a str, TomlNode<'a>)],
    prefix: &[&'a str],
) {
    let mut subtables: Vec<(&str, &[(&str, TomlNode)])> = Vec::new();
    let mut array_tables: Vec<(&str, &[TomlNode])> = Vec::new();

    for (key, val) in entries {
        match val {
            TomlNode::Table(children) => {
                subtables.push((key, children));
            }
            TomlNode::Array(items) if is_array_of_tables(items) => {
                array_tables.push((key, items));
            }
            _ => {
                write_key(out, key);
                out.push_str(" = ");
                write_value(out, val);
                out.push('\n');
            }
        }
    }

    for (key, children) in &subtables {
        out.push('\n');
        out.push('[');
        write_header_path(out, prefix, key);
        out.push_str("]\n");

        let mut new_prefix = prefix.to_vec();
        new_prefix.push(key);
        write_table_entries(out, children, &new_prefix);
    }

    for (key, items) in &array_tables {
        for item in *items {
            if let TomlNode::Table(children) = item {
                out.push('\n');
                out.push_str("[[");
                write_header_path(out, prefix, key);
                out.push_str("]]\n");

                let mut new_prefix = prefix.to_vec();
                new_prefix.push(key);
                write_table_entries(out, children, &new_prefix);
            }
        }
    }
}

fn write_value(out: &mut String, node: &TomlNode) {
    match node {
        TomlNode::String(s) => {
            out.push('"');
            push_toml_escaped(out, s);
            out.push('"');
        }
        TomlNode::Integer(n) => out.push_str(&n.to_string()),
        TomlNode::Float(f) => {
            if f.is_finite() {
                out.push_str(&format!("{f}"));
            } else if f.is_nan() {
                out.push_str("nan");
            } else if *f > 0.0 {
                out.push_str("inf");
            } else {
                out.push_str("-inf");
            }
        }
        TomlNode::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        TomlNode::Array(items) => {
            out.push('[');
            let mut first = true;
            for item in items {
                if !first {
                    out.push_str(", ");
                }
                write_value(out, item);
                first = false;
            }
            out.push(']');
        }
        TomlNode::Table(pairs) => {
            out.push('{');
            let mut first = true;
            for (k, v) in pairs {
                if !first {
                    out.push_str(", ");
                }
                write_key(out, k);
                out.push_str(" = ");
                write_value(out, v);
                first = false;
            }
            out.push('}');
        }
    }
}

fn write_key(out: &mut String, key: &str) {
    let needs_quotes = key.is_empty()
        || key
            .chars()
            .any(|c| !c.is_ascii_alphanumeric() && c != '-' && c != '_');
    if needs_quotes {
        out.push('"');
        push_toml_escaped(out, key);
        out.push('"');
    } else {
        out.push_str(key);
    }
}

pub fn push_toml_escaped(out: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if c.is_ascii_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
}

#[cfg(feature = "txt")]
pub(crate) fn write_from_plain_text(text: &str) -> String {
    write_toml(&[("text", TomlNode::String(text))])
}

pub fn push_toml_str(out: &mut String, key: &str, value: &str) {
    out.push_str(&write_toml(&[(key, TomlNode::String(value))]));
}

/// Writes a numeric TOML lexeme, or nothing if the lexeme is not numeric.
pub fn push_toml_num(out: &mut String, key: &str, value: &str) {
    let lexeme = value.trim();
    if lexeme.contains(['\r', '\n', '#']) || lexeme.is_empty() {
        return;
    }
    let probe = format!("n = {lexeme}");
    if super::parser::parse_toml(probe.as_bytes()).is_err()
        || super::parser::parse_toml_number(lexeme).is_none()
    {
        return;
    }
    write_key(out, key);
    out.push_str(" = ");
    out.push_str(lexeme);
    out.push('\n');
}

pub fn push_toml_section(out: &mut String, section: &str) {
    push_section(out, section, false);
}

pub fn push_toml_array_section(out: &mut String, section: &str) {
    push_section(out, section, true);
}

fn push_section(out: &mut String, section: &str, array: bool) {
    out.push_str(if array { "[[" } else { "[" });
    for (i, part) in section.split('.').enumerate() {
        if i > 0 {
            out.push('.');
        }
        write_key(out, part);
    }
    out.push_str(if array { "]]\n" } else { "]\n" });
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::renderer::sorted_entries;
use crate::core::omni::value::OmniValue;
pub(crate) fn write_toml_omni(value: &OmniValue) -> Result<String, ConvertError> {
    let out = match value {
        OmniValue::Map(entries) => {
            let toml: Vec<(&str, crate::desktop::toml::writer::TomlNode<'_>)> =
                sorted_entries(entries)
                    .into_iter()
                    .map(|(key, entry)| (key.as_str(), omni_to_toml(entry)))
                    .collect();
            crate::desktop::toml::writer::write_toml(&toml)
        }
        OmniValue::Table { headers, rows } => {
            let items = rows
                .iter()
                .map(|row| {
                    crate::desktop::toml::writer::TomlNode::Table(
                        headers
                            .iter()
                            .zip(row.iter())
                            .map(|(header, entry)| (header.as_str(), omni_to_toml(entry)))
                            .collect(),
                    )
                })
                .collect();
            crate::desktop::toml::writer::write_toml(&[(
                "item",
                crate::desktop::toml::writer::TomlNode::Array(items),
            )])
        }
        OmniValue::Array(items) => {
            let all_maps = items.iter().all(|item| matches!(item, OmniValue::Map(_)));
            if all_maps {
                crate::desktop::toml::writer::write_toml(&[(
                    "item",
                    crate::desktop::toml::writer::TomlNode::Array(
                        items.iter().map(omni_to_toml).collect(),
                    ),
                )])
            } else {
                crate::desktop::toml::writer::write_toml(&[(
                    "value",
                    crate::desktop::toml::writer::TomlNode::Array(
                        items.iter().map(omni_to_toml).collect(),
                    ),
                )])
            }
        }
        _ => {
            return Err(ConvertError::structure(
                "TOML requires a map at the top level",
            ));
        }
    };
    crate::desktop::toml::validate_toml(out.as_bytes())
        .map_err(|e| ConvertError::parse(format!("{:?}", e.kind)))?;
    Ok(out)
}

fn omni_to_toml(value: &OmniValue) -> crate::desktop::toml::writer::TomlNode<'_> {
    use crate::desktop::toml::writer::TomlNode;

    match value {
        OmniValue::Null => TomlNode::String("null"),
        OmniValue::Bool(boolean) => TomlNode::Bool(*boolean),
        OmniValue::Integer(integer) => TomlNode::Integer(*integer),
        OmniValue::Float(float) => TomlNode::Float(*float),
        OmniValue::String(text) => TomlNode::String(text),
        OmniValue::Array(items) => TomlNode::Array(items.iter().map(omni_to_toml).collect()),
        OmniValue::Map(entries) => TomlNode::Table(
            sorted_entries(entries)
                .into_iter()
                .map(|(key, entry)| (key.as_str(), omni_to_toml(entry)))
                .collect(),
        ),
        OmniValue::Table { headers, rows } => TomlNode::Array(
            rows.iter()
                .map(|row| {
                    TomlNode::Table(
                        headers
                            .iter()
                            .zip(row.iter())
                            .map(|(header, entry)| (header.as_str(), omni_to_toml(entry)))
                            .collect(),
                    )
                })
                .collect(),
        ),
    }
}
