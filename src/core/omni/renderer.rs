//! Format-neutral inspection and rendering helpers for `OmniValue`.

use super::value::OmniValue;

pub fn is_scalar(value: &OmniValue) -> bool {
    matches!(
        value,
        OmniValue::Null
            | OmniValue::Bool(_)
            | OmniValue::Integer(_)
            | OmniValue::Float(_)
            | OmniValue::String(_)
    )
}
pub fn is_container(value: &OmniValue) -> bool {
    !is_scalar(value)
}
pub fn is_empty(value: &OmniValue) -> bool {
    match value {
        OmniValue::Null => true,
        OmniValue::String(v) => v.is_empty(),
        OmniValue::Array(v) => v.is_empty(),
        OmniValue::Map(v) => v.is_empty(),
        OmniValue::Table { headers, rows } => headers.is_empty() && rows.is_empty(),
        _ => false,
    }
}
pub fn node_count(value: &OmniValue) -> usize {
    match value {
        OmniValue::Null
        | OmniValue::Bool(_)
        | OmniValue::Integer(_)
        | OmniValue::Float(_)
        | OmniValue::String(_) => 1,
        OmniValue::Array(values) => 1 + values.iter().map(node_count).sum::<usize>(),
        OmniValue::Map(values) => 1 + values.iter().map(|(_, v)| node_count(v)).sum::<usize>(),
        OmniValue::Table { rows, .. } => {
            1 + rows
                .iter()
                .flat_map(|row| row.iter().map(node_count))
                .sum::<usize>()
        }
    }
}
pub fn value_depth(value: &OmniValue) -> usize {
    match value {
        OmniValue::Null
        | OmniValue::Bool(_)
        | OmniValue::Integer(_)
        | OmniValue::Float(_)
        | OmniValue::String(_) => 1,
        OmniValue::Array(values) => 1 + values.iter().map(value_depth).max().unwrap_or(0),
        OmniValue::Map(values) => {
            1 + values
                .iter()
                .map(|(_, v)| value_depth(v))
                .max()
                .unwrap_or(0)
        }
        OmniValue::Table { rows, .. } => {
            1 + rows
                .iter()
                .flat_map(|row| row.iter().map(value_depth))
                .max()
                .unwrap_or(0)
        }
    }
}
pub(crate) fn sorted_entries(entries: &[(String, OmniValue)]) -> Vec<(&String, &OmniValue)> {
    let mut values = entries
        .iter()
        .map(|(key, value)| (key, value))
        .collect::<Vec<_>>();
    values.sort_by_key(|(key, _)| *key);
    values
}
pub fn compact_string(value: &OmniValue) -> String {
    match value {
        OmniValue::Null => "null".into(),
        OmniValue::Bool(v) => v.to_string(),
        OmniValue::Integer(v) => v.to_string(),
        OmniValue::Float(v) => v.to_string(),
        OmniValue::String(v) => v.clone(),
        OmniValue::Array(values) => format!(
            "[{}]",
            values
                .iter()
                .map(compact_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        OmniValue::Map(values) => format!(
            "{{{}}}",
            sorted_entries(values)
                .into_iter()
                .map(|(key, value)| format!("{key}: {}", compact_string(value)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        OmniValue::Table { headers, rows } => format!(
            "table(headers=[{}], rows={})",
            headers.join(", "),
            rows.len()
        ),
    }
}
