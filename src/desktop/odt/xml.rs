use crate::core::omni::value::OmniValue;

pub(super) fn field<'a>(value: &'a OmniValue, name: &str) -> Option<&'a OmniValue> {
    value
        .as_map()?
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v)
}

pub(super) fn attr<'a>(node: &'a OmniValue, name: &str) -> Option<&'a str> {
    field(field(node, "@attrs")?, name)?.as_str()
}

pub(super) fn tag(node: &OmniValue) -> &str {
    field(node, "@tag")
        .and_then(OmniValue::as_str)
        .unwrap_or("")
}

pub(super) fn children(node: &OmniValue) -> &[OmniValue] {
    field(node, "@children")
        .and_then(OmniValue::as_array)
        .unwrap_or_default()
}

pub(super) fn child<'a>(node: &'a OmniValue, name: &str) -> Option<&'a OmniValue> {
    children(node).iter().find(|node| tag(node) == name)
}

// Convert XML prefixes to known ODF namespace names before interpreting content.
pub(super) fn normalize(node: &mut OmniValue) {
    visit(node, &mut Vec::new());
}

fn visit(node: &mut OmniValue, namespaces: &mut Vec<(String, &'static str)>) {
    let OmniValue::Map(fields) = node else {
        return;
    };
    let start = namespaces.len();
    if let Some((_, OmniValue::Map(attrs))) = fields.iter_mut().find(|(k, _)| k == "@attrs") {
        for (name, value) in attrs.iter() {
            if let Some(key) = name
                .strip_prefix("xmlns:")
                .or_else(|| (name == "xmlns").then_some(""))
            {
                let uri = value.as_str().unwrap_or_default();
                let prefix = match uri {
                    "urn:oasis:names:tc:opendocument:xmlns:office:1.0" => "office",
                    "urn:oasis:names:tc:opendocument:xmlns:text:1.0" => "text",
                    "urn:oasis:names:tc:opendocument:xmlns:table:1.0" => "table",
                    "urn:oasis:names:tc:opendocument:xmlns:style:1.0" => "style",
                    "urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" => "fo",
                    "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" => "manifest",
                    _ => "?",
                };
                namespaces.push((key.to_owned(), prefix));
            }
        }
        for (key, _) in attrs {
            if !key.starts_with("xmlns") && key.contains(':') {
                *key = qualified(key, namespaces);
            }
        }
    }
    for (key, value) in fields {
        match (key.as_str(), value) {
            ("@tag", OmniValue::String(name)) => *name = qualified(name, namespaces),
            ("@children", OmniValue::Array(items)) => {
                for child in items {
                    visit(child, namespaces);
                }
            }
            _ => {}
        }
    }
    namespaces.truncate(start);
}

fn qualified(name: &str, scopes: &[(String, &'static str)]) -> String {
    let (prefix, local) = name.split_once(':').unwrap_or(("", name));
    let decoded = scopes
        .iter()
        .rev()
        .find(|(key, _)| key == prefix)
        .map(|pair| pair.1);
    match decoded {
        Some(ns) if ns != "?" => format!("{ns}:{local}"),
        _ => format!("?:{local}"),
    }
}
