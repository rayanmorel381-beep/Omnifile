//! Shared representation and resource limits for this codec.
use crate::core::omni::{errors::ConvertError, value::OmniValue as Value};

pub(super) const MAX_SHEETS: usize = 128;
pub(super) const MAX_CELLS: usize = 250_000;
pub(super) const MAX_ROW: usize = 1_048_576;
pub(super) const MAX_COL: usize = 16_384;
pub(super) const MAX_PART_BYTES: usize = 16 * 1024 * 1024;
pub(super) const MAX_EXPANDED_BYTES: usize = 64 * 1024 * 1024;

pub(super) fn bad(reason: &str) -> ConvertError {
    ConvertError::structure(format!("XLSX: {reason}"))
}

pub(super) fn get<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
    node.as_map()?
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v)
}

pub(super) fn object(fields: impl IntoIterator<Item = (&'static str, Value)>) -> Value {
    Value::Map(
        fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

pub(super) fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

pub(super) fn tag(node: &Value) -> &str {
    get(node, "@tag").and_then(Value::as_str).map_or("", local)
}

pub(super) fn children(node: &Value) -> impl Iterator<Item = &Value> {
    get(node, "@children")
        .and_then(Value::as_array)
        .unwrap_or_default()
        .iter()
}

pub(super) fn child<'a>(node: &'a Value, name: &str) -> Option<&'a Value> {
    children(node).find(|n| tag(n) == name)
}

pub(super) fn attr<'a>(node: &'a Value, name: &str) -> Option<&'a str> {
    get(node, "@attrs")?
        .as_map()?
        .iter()
        .find(|(k, _)| k == name)
        .and_then(|(_, v)| v.as_str())
}

pub(super) fn attr_local<'a>(node: &'a Value, name: &str) -> Option<&'a str> {
    get(node, "@attrs")?
        .as_map()?
        .iter()
        .find(|(k, _)| local(k) == name)
        .and_then(|(_, v)| v.as_str())
}

pub(super) fn text(node: &Value) -> String {
    children(node).filter_map(Value::as_str).collect()
}

pub(super) fn expect(node: &Value, name: &str, namespaces: &[&str]) -> Result<(), ConvertError> {
    let full = get(node, "@tag")
        .and_then(Value::as_str)
        .ok_or_else(|| bad("missing XML root"))?;
    let key = full.split_once(':').map_or_else(
        || "xmlns".to_owned(),
        |(prefix, _)| format!("xmlns:{prefix}"),
    );
    if tag(node) != name || !attr(node, &key).is_some_and(|ns| namespaces.contains(&ns)) {
        return Err(bad("invalid XML part root or namespace"));
    }
    Ok(())
}

pub(super) const SPREADSHEET_NS: &[&str] = &[
    "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
    "http://purl.oclc.org/ooxml/spreadsheetml/main",
];
