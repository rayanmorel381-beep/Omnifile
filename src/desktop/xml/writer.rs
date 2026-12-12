//! XML serialization helpers and writer-side node definitions.

/// Writer-side XML node representation used by the serializer.
pub enum XmlNode<'a> {
    Element {
        tag: &'a str,
        attrs: Vec<(&'a str, &'a str)>,
        children: Vec<XmlNode<'a>>,
    },
    SelfClosing {
        tag: &'a str,
        attrs: Vec<(&'a str, &'a str)>,
    },
    Text(&'a str),
    Comment(&'a str),
    Cdata(&'a str),
    ProcessingInstruction {
        target: &'a str,
        content: &'a str,
    },
    Raw(&'a str),
}

/// Serializes XML writer nodes into an XML document or fragment.
pub fn write_xml(nodes: &[XmlNode], declaration: bool) -> String {
    let mut out = String::new();
    if declaration {
        out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    }
    for node in nodes {
        write_node(&mut out, node);
    }
    out
}

fn write_node(out: &mut String, node: &XmlNode) {
    match node {
        XmlNode::Element {
            tag,
            attrs,
            children,
        } => {
            out.push('<');
            out.push_str(tag);
            write_attrs(out, attrs);
            if children.is_empty() {
                out.push_str(" />");
            } else {
                out.push('>');
                for child in children {
                    write_node(out, child);
                }
                out.push_str("</");
                out.push_str(tag);
                out.push('>');
            }
        }
        XmlNode::SelfClosing { tag, attrs } => {
            out.push('<');
            out.push_str(tag);
            write_attrs(out, attrs);
            out.push_str(" />");
        }
        XmlNode::Text(t) => escape_text(out, t),
        XmlNode::Comment(c) => {
            out.push_str("<!--");
            out.push_str(c);
            out.push_str("-->");
        }
        XmlNode::Cdata(c) => {
            out.push_str("<![CDATA[");
            out.push_str(c);
            out.push_str("]]>");
        }
        XmlNode::ProcessingInstruction { target, content } => {
            out.push_str("<?");
            out.push_str(target);
            if !content.is_empty() {
                out.push(' ');
                out.push_str(content);
            }
            out.push_str("?>");
        }
        XmlNode::Raw(r) => out.push_str(r),
    }
}

fn write_attrs(out: &mut String, attrs: &[(&str, &str)]) {
    for (k, v) in attrs {
        out.push(' ');
        out.push_str(k);
        out.push_str("=\"");
        escape_attr(out, v);
        out.push('"');
    }
}

fn escape_text(out: &mut String, s: &str) {
    for c in s.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            c => out.push(c),
        }
    }
}

fn escape_attr(out: &mut String, s: &str) {
    for c in s.chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
}

/// Renders a small XML sample containing a comment, CDATA section, processing instruction, and raw text node.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::render_xml_special;
///
/// let xml = render_xml_special("note", "raw <x>", "xml-stylesheet", "href=\"style.xsl\"", "hello");
/// assert!(xml.contains("note"));
/// assert!(xml.contains("<![CDATA["));
/// assert!(xml.contains("xml-stylesheet"));
/// ```
pub fn render_xml_special(
    comment: &str,
    cdata: &str,
    pi_target: &str,
    pi_content: &str,
    raw: &str,
) -> String {
    use crate::desktop::xml::writer::XmlNode;
    crate::desktop::xml::writer::write_xml(
        &[
            XmlNode::Comment(comment),
            XmlNode::Cdata(cdata),
            XmlNode::ProcessingInstruction {
                target: pi_target,
                content: pi_content,
            },
            XmlNode::Raw(raw),
        ],
        false,
    )
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::renderer::sorted_entries;
use crate::core::omni::value::OmniValue;
enum OwnedXml {
    Element {
        tag: String,
        attrs: Vec<(String, String)>,
        children: Vec<OwnedXml>,
    },
    SelfClosing {
        tag: String,
        attrs: Vec<(String, String)>,
    },
    Text(String),
}

pub(crate) fn write_xml_omni(value: &OmniValue) -> Result<String, ConvertError> {
    let owned = omni_to_owned_xml(value);
    let node = owned_to_xml(&owned);
    let out = crate::desktop::xml::writer::write_xml(&[node], true);
    crate::desktop::xml::validate_xml(out.as_bytes())
        .map_err(|e| ConvertError::parse(format!("{:?}", e.kind)))?;
    Ok(out)
}

fn omni_to_owned_xml(value: &OmniValue) -> OwnedXml {
    omni_to_named_xml(None, value)
}

fn omni_to_named_xml(tag_override: Option<&str>, value: &OmniValue) -> OwnedXml {
    match value {
        OmniValue::Map(entries) => {
            let tag_name = entries
                .iter()
                .find(|(key, _)| key == "@tag")
                .and_then(|(_, value)| value.as_str())
                .or(tag_override)
                .unwrap_or("object");
            let (tag, mut attrs) = xml_tag_for_key(tag_name);
            let mut user_attrs = entries
                .iter()
                .find(|(key, _)| key == "@attrs")
                .and_then(|(_, value)| value.as_map())
                .map(|attrs| {
                    let mut pairs: Vec<(String, String)> = attrs
                        .iter()
                        .map(|(name, value)| {
                            (name.clone(), value.as_str().unwrap_or("").to_owned())
                        })
                        .collect();
                    pairs.sort_by(|(left, _), (right, _)| left.cmp(right));
                    pairs
                })
                .unwrap_or_default();
            attrs.append(&mut user_attrs);

            let mut children = entries
                .iter()
                .find(|(key, _)| key == "@children")
                .and_then(|(_, value)| value.as_array())
                .map(|items| {
                    items
                        .iter()
                        .map(|item| omni_to_named_xml(Some("item"), item))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();

            if children.is_empty() {
                for (key, entry) in sorted_entries(entries) {
                    if matches!(key.as_str(), "@tag" | "@attrs" | "@children") {
                        continue;
                    }
                    children.push(omni_to_named_xml(Some(key.as_str()), entry));
                }
            }

            if children.is_empty() {
                OwnedXml::SelfClosing { tag, attrs }
            } else {
                OwnedXml::Element {
                    tag,
                    attrs,
                    children,
                }
            }
        }
        OmniValue::Array(items) => {
            let (tag, attrs) = xml_tag_for_key(tag_override.unwrap_or("array"));
            OwnedXml::Element {
                tag,
                attrs,
                children: items
                    .iter()
                    .map(|item| omni_to_named_xml(Some("item"), item))
                    .collect(),
            }
        }
        OmniValue::Table { headers, rows } => {
            let (tag, attrs) = xml_tag_for_key(tag_override.unwrap_or("table"));
            OwnedXml::Element {
                tag,
                attrs,
                children: rows
                    .iter()
                    .map(|row| OwnedXml::Element {
                        tag: "row".to_owned(),
                        attrs: Vec::new(),
                        children: headers
                            .iter()
                            .zip(row.iter())
                            .map(|(header, entry)| omni_to_named_xml(Some(header.as_str()), entry))
                            .collect(),
                    })
                    .collect(),
            }
        }
        OmniValue::String(text) => match tag_override {
            Some(tag_name) => {
                let (tag, attrs) = xml_tag_for_key(tag_name);
                OwnedXml::Element {
                    tag,
                    attrs,
                    children: vec![OwnedXml::Text(text.clone())],
                }
            }
            None => OwnedXml::Text(text.clone()),
        },
        OmniValue::Null => {
            let (tag, attrs) = xml_tag_for_key(tag_override.unwrap_or("null"));
            OwnedXml::SelfClosing { tag, attrs }
        }
        OmniValue::Bool(boolean) => {
            let (tag, attrs) = xml_tag_for_key(tag_override.unwrap_or("bool"));
            OwnedXml::Element {
                tag,
                attrs,
                children: vec![OwnedXml::Text(
                    if *boolean { "true" } else { "false" }.to_owned(),
                )],
            }
        }
        OmniValue::Integer(integer) => {
            let (tag, attrs) = xml_tag_for_key(tag_override.unwrap_or("number"));
            OwnedXml::Element {
                tag,
                attrs,
                children: vec![OwnedXml::Text(integer.to_string())],
            }
        }
        OmniValue::Float(float) => {
            let (tag, attrs) = xml_tag_for_key(tag_override.unwrap_or("number"));
            OwnedXml::Element {
                tag,
                attrs,
                children: vec![OwnedXml::Text(float.to_string())],
            }
        }
    }
}

fn xml_tag_for_key(name: &str) -> (String, Vec<(String, String)>) {
    let mut tag = String::new();
    for (index, ch) in name.chars().enumerate() {
        let valid = if index == 0 {
            ch.is_ascii_alphabetic() || ch == '_' || ch == ':'
        } else {
            ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.' | ':')
        };
        tag.push(if valid { ch } else { '_' });
    }

    if tag.is_empty() {
        tag.push_str("item");
    }
    if tag
        .as_bytes()
        .first()
        .is_some_and(|byte| byte.is_ascii_digit())
    {
        tag.insert(0, '_');
    }

    let attrs = if tag == name {
        Vec::new()
    } else {
        vec![("name".to_owned(), name.to_owned())]
    };

    (tag, attrs)
}

fn owned_to_xml(value: &OwnedXml) -> crate::desktop::xml::writer::XmlNode<'_> {
    use crate::desktop::xml::writer::XmlNode;

    match value {
        OwnedXml::Element {
            tag,
            attrs,
            children,
        } => XmlNode::Element {
            tag,
            attrs: attrs
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str()))
                .collect(),
            children: children.iter().map(owned_to_xml).collect(),
        },
        OwnedXml::SelfClosing { tag, attrs } => XmlNode::SelfClosing {
            tag,
            attrs: attrs
                .iter()
                .map(|(key, value)| (key.as_str(), value.as_str()))
                .collect(),
        },
        OwnedXml::Text(text) => XmlNode::Text(text),
    }
}
