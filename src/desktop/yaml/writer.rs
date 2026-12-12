//! YAML serialization helpers and writer-side node definitions.

/// Writer-side YAML node representation used by the serializer.
pub enum YamlNode<'a> {
    Null,
    Scalar(&'a str),
    Sequence(Vec<YamlNode<'a>>),
    Mapping(Vec<(&'a str, YamlNode<'a>)>),
}

/// Serializes a YAML writer node into textual YAML.
pub fn write_yaml(node: &YamlNode) -> String {
    let mut out = String::new();
    write_value(&mut out, node, 0);
    out
}

fn write_value(out: &mut String, node: &YamlNode, indent: usize) {
    match node {
        YamlNode::Null => out.push_str("null\n"),
        YamlNode::Scalar(s) => {
            write_scalar(out, s);
            out.push('\n');
        }
        YamlNode::Sequence(items) => {
            if items.is_empty() {
                push_indent(out, indent);
                out.push_str("[]\n");
                return;
            }
            for item in items {
                push_indent(out, indent);
                out.push_str("- ");
                match item {
                    YamlNode::Null => out.push_str("null\n"),
                    YamlNode::Scalar(s) => {
                        write_scalar(out, s);
                        out.push('\n');
                    }
                    YamlNode::Mapping(pairs) if !pairs.is_empty() => {
                        write_mapping(out, pairs, indent + 2, true);
                    }
                    _ => {
                        out.push('\n');
                        write_value(out, item, indent + 2);
                    }
                }
            }
        }
        YamlNode::Mapping(pairs) => {
            if pairs.is_empty() {
                push_indent(out, indent);
                out.push_str("{}\n");
                return;
            }
            write_mapping(out, pairs, indent, false);
        }
    }
}

fn write_mapping(out: &mut String, pairs: &[(&str, YamlNode)], indent: usize, inline_first: bool) {
    for (i, (key, val)) in pairs.iter().enumerate() {
        if i != 0 || !inline_first {
            push_indent(out, indent);
        }
        write_scalar(out, key);
        out.push(':');
        match val {
            YamlNode::Null => out.push_str(" null\n"),
            YamlNode::Scalar(s) => {
                out.push(' ');
                write_scalar(out, s);
                out.push('\n');
            }
            _ => {
                out.push('\n');
                write_value(out, val, indent + 2);
            }
        }
    }
}

fn write_scalar(out: &mut String, s: &str) {
    if needs_quoting(s) {
        out.push('"');
        for c in s.chars() {
            match c {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                c => out.push(c),
            }
        }
        out.push('"');
    } else {
        out.push_str(s);
    }
}

fn needs_quoting(s: &str) -> bool {
    if s.is_empty() {
        return true;
    }
    if matches!(
        s,
        "true" | "false" | "null" | "~" | "yes" | "no" | "on" | "off"
    ) {
        return true;
    }
    let first = s.chars().next().unwrap();
    if matches!(
        first,
        '-' | ':'
            | '#'
            | '['
            | ']'
            | '{'
            | '}'
            | '&'
            | '*'
            | '!'
            | '|'
            | '>'
            | '\''
            | '"'
            | '%'
            | '@'
            | '`'
    ) {
        return true;
    }
    s.contains([':', '#', '\n', '\r'])
}

fn push_indent(out: &mut String, indent: usize) {
    for _ in 0..indent {
        out.push(' ');
    }
}

fn mapping<'a>(fields: &[(&'a str, &'a str)]) -> YamlNode<'a> {
    YamlNode::Mapping(
        fields
            .iter()
            .map(|(key, value)| (*key, YamlNode::Scalar(value)))
            .collect(),
    )
}

pub fn write_yaml_map(fields: &[(&str, &str)]) -> String {
    write_yaml(&mapping(fields))
}

pub fn write_yaml_document(
    header: &[(&str, &str)],
    list_key: &str,
    items: &[Vec<(&str, &str)>],
) -> String {
    let mut entries: Vec<_> = header
        .iter()
        .map(|(key, value)| (*key, YamlNode::Scalar(value)))
        .collect();
    entries.push((
        list_key,
        YamlNode::Sequence(items.iter().map(|item| mapping(item)).collect()),
    ));
    write_yaml(&YamlNode::Mapping(entries))
}

pub fn push_yaml_value(out: &mut String, value: &str) {
    write_scalar(out, value);
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::renderer::sorted_entries;
use crate::core::omni::value::OmniValue;
enum OwnedYaml {
    Null,
    Scalar(String),
    Sequence(Vec<OwnedYaml>),
    Mapping(Vec<(String, OwnedYaml)>),
}

pub(crate) fn write_yaml_omni(value: &OmniValue) -> Result<String, ConvertError> {
    let owned = omni_to_owned_yaml(value);
    let node = owned_to_yaml(&owned);
    let out = crate::desktop::yaml::writer::write_yaml(&node);
    crate::desktop::yaml::validate_yaml(out.as_bytes())
        .map_err(|e| ConvertError::parse(format!("{:?}", e.kind)))?;
    Ok(out)
}

fn omni_to_owned_yaml(value: &OmniValue) -> OwnedYaml {
    match value {
        OmniValue::Null => OwnedYaml::Null,
        OmniValue::Bool(boolean) => {
            OwnedYaml::Scalar(if *boolean { "true" } else { "false" }.to_owned())
        }
        OmniValue::Integer(integer) => OwnedYaml::Scalar(integer.to_string()),
        OmniValue::Float(float) => OwnedYaml::Scalar(format_yaml_float(*float)),
        OmniValue::String(text) => OwnedYaml::Scalar(text.clone()),
        OmniValue::Array(items) => {
            OwnedYaml::Sequence(items.iter().map(omni_to_owned_yaml).collect())
        }
        OmniValue::Map(entries) => OwnedYaml::Mapping(
            sorted_entries(entries)
                .into_iter()
                .map(|(key, entry)| (key.clone(), omni_to_owned_yaml(entry)))
                .collect(),
        ),
        OmniValue::Table { headers, rows } => OwnedYaml::Sequence(
            rows.iter()
                .map(|row| {
                    OwnedYaml::Mapping(
                        headers
                            .iter()
                            .zip(row.iter())
                            .map(|(header, entry)| (header.clone(), omni_to_owned_yaml(entry)))
                            .collect(),
                    )
                })
                .collect(),
        ),
    }
}

fn owned_to_yaml(value: &OwnedYaml) -> crate::desktop::yaml::writer::YamlNode<'_> {
    use crate::desktop::yaml::writer::YamlNode;

    match value {
        OwnedYaml::Null => YamlNode::Null,
        OwnedYaml::Scalar(text) => YamlNode::Scalar(text),
        OwnedYaml::Sequence(items) => YamlNode::Sequence(items.iter().map(owned_to_yaml).collect()),
        OwnedYaml::Mapping(entries) => YamlNode::Mapping(
            entries
                .iter()
                .map(|(key, entry)| (key.as_str(), owned_to_yaml(entry)))
                .collect(),
        ),
    }
}

fn format_yaml_float(float: f64) -> String {
    if float.is_nan() {
        return ".nan".to_owned();
    }
    if float.is_infinite() {
        return if float > 0.0 {
            ".inf".to_owned()
        } else {
            "-.inf".to_owned()
        };
    }
    let rendered = float.to_string();
    if rendered.contains('.') || rendered.contains('e') || rendered.contains('E') {
        rendered
    } else {
        rendered + ".0"
    }
}
