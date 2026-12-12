//! Markdown serialization helpers.

use super::inline::MdInline;
use super::value::MdNode;

/// Serializes a Markdown AST back into Markdown text.
pub fn write_md(node: &MdNode) -> String {
    let mut out = String::new();
    write_block(&mut out, node, false);
    out
}

fn write_block(out: &mut String, node: &MdNode, trailing_newline: bool) {
    match node {
        MdNode::Document { children } => {
            for (i, child) in children.iter().enumerate() {
                if i > 0 {
                    out.push('\n');
                }
                write_block(out, child, false);
            }
        }
        MdNode::Heading { level, text } => {
            let lvl = (*level).clamp(1, 6);
            for _ in 0..lvl {
                out.push('#');
            }
            out.push(' ');
            out.push_str(text);
            out.push('\n');
        }
        MdNode::Paragraph { spans } => {
            for inline in spans {
                write_inline(out, inline);
            }
            out.push('\n');
        }
        MdNode::CodeBlock { lang, content } => {
            out.push_str("```");
            if let Some(l) = lang {
                out.push_str(l);
            }
            out.push('\n');
            out.push_str(content);
            if !content.ends_with('\n') {
                out.push('\n');
            }
            out.push_str("```\n");
        }
        MdNode::BlockQuote { children } => {
            let mut inner = String::new();
            for (i, child) in children.iter().enumerate() {
                if i > 0 {
                    inner.push('\n');
                }
                write_block(&mut inner, child, false);
            }
            for line in inner.lines() {
                out.push_str("> ");
                out.push_str(line);
                out.push('\n');
            }
        }
        MdNode::List { ordered, items } => {
            let mut counter = 1usize;
            for item in items {
                if *ordered {
                    out.push_str(&format!("{counter}. "));
                    counter += 1;
                } else {
                    out.push_str("- ");
                }
                write_block(out, item, true);
            }
        }
        MdNode::ListItem { children } => {
            for inline in children {
                write_inline(out, inline);
            }
            if trailing_newline {
                out.push('\n');
            }
        }
        MdNode::ThematicBreak => out.push_str("---\n"),
        MdNode::Table { headers, rows } => {
            write_table(out, headers, rows);
        }
    }
}

fn write_inline(out: &mut String, inline: &MdInline) {
    match inline {
        MdInline::Text(t) => out.push_str(t),
        MdInline::Bold(t) => {
            out.push_str("**");
            out.push_str(t);
            out.push_str("**");
        }
        MdInline::Italic(t) => {
            out.push('*');
            out.push_str(t);
            out.push('*');
        }
        MdInline::Code(t) => {
            out.push('`');
            out.push_str(t);
            out.push('`');
        }
        MdInline::Link { text, url } => {
            out.push('[');
            out.push_str(text);
            out.push_str("](");
            out.push_str(url);
            out.push(')');
        }
        MdInline::Image { alt, url } => {
            out.push_str("![");
            out.push_str(alt);
            out.push_str("](");
            out.push_str(url);
            out.push(')');
        }
        MdInline::Math(t) => {
            out.push_str("\\(");
            out.push_str(t);
            out.push_str("\\)");
        }
    }
}

fn escape_pipe(s: &str) -> String {
    s.replace('\\', "\\\\").replace('|', "\\|")
}

fn write_table(out: &mut String, headers: &[String], rows: &[Vec<String>]) {
    if headers.is_empty() {
        return;
    }
    out.push('|');
    for h in headers {
        out.push(' ');
        out.push_str(&escape_pipe(h));
        out.push_str(" |");
    }
    out.push('\n');
    out.push('|');
    for _ in headers {
        out.push_str(" --- |");
    }
    out.push('\n');
    for row in rows {
        out.push('|');
        for cell in row {
            out.push(' ');
            out.push_str(&escape_pipe(cell));
            out.push_str(" |");
        }
        out.push('\n');
    }
}

/// Writes a single Markdown heading.
pub fn write_md_heading(level: u8, text: &str) -> String {
    write_md(&MdNode::Heading {
        level: level.clamp(1, 6),
        text: text.replace(['\r', '\n'], " "),
    })
}

/// Writes a code block with a fence longer than any backtick run in its content.
pub fn write_md_code_block(content: &str) -> String {
    let ticks = content
        .split(|c| c != '\x60')
        .map(str::len)
        .max()
        .unwrap_or(0);
    let fence = "\x60".repeat(ticks.saturating_add(1).max(3));
    format!(
        "{fence}\n{content}{}{fence}\n",
        if content.ends_with('\n') { "" } else { "\n" }
    )
}

/// Writes a Markdown table with escaped cell separators.
pub fn write_md_table(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    format_row(&mut out, headers.iter().copied());
    out.push('|');
    for _ in headers {
        out.push_str("---|");
    }
    out.push('\n');
    for row in rows {
        format_row(
            &mut out,
            (0..headers.len()).map(|i| row.get(i).map_or("", String::as_str)),
        );
    }
    out
}

/// Appends one escaped Markdown table row.
pub fn write_md_row(out: &mut String, label: &str, value: &str) {
    format_row(out, [label, value]);
}

fn format_row<'a>(out: &mut String, fields: impl IntoIterator<Item = &'a str>) {
    out.push('|');
    for field in fields {
        out.push(' ');
        for ch in field.chars() {
            if ch == '|' {
                out.push('\\');
            }
            out.push(if matches!(ch, '\r' | '\n') { ' ' } else { ch });
        }
        out.push_str(" |");
    }
    out.push('\n');
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::renderer::sorted_entries;
use crate::core::omni::value::OmniValue;

pub(crate) fn write_markdown_omni(value: &OmniValue) -> Result<String, ConvertError> {
    let node = omni_to_markdown(value);
    let out = crate::desktop::markdown::writer::write_md(&node);
    crate::desktop::markdown::validate_md(out.as_bytes())
        .map_err(|e| ConvertError::parse(format!("{:?}", e.kind)))?;
    Ok(out)
}

fn omni_to_markdown(value: &OmniValue) -> MdNode {
    match value {
        OmniValue::Null => MdNode::Document {
            children: Vec::new(),
        },
        OmniValue::Bool(boolean) => MdNode::Paragraph {
            spans: vec![MdInline::Text(
                if *boolean { "true" } else { "false" }.to_owned(),
            )],
        },
        OmniValue::Integer(integer) => MdNode::Paragraph {
            spans: vec![MdInline::Text(integer.to_string())],
        },
        OmniValue::Float(float) => MdNode::Paragraph {
            spans: vec![MdInline::Text(float.to_string())],
        },
        OmniValue::String(text) => MdNode::Paragraph {
            spans: vec![MdInline::Text(text.clone())],
        },
        OmniValue::Array(items) => MdNode::Document {
            children: items.iter().map(omni_to_markdown).collect(),
        },
        OmniValue::Map(entries) => {
            if let Some((_, node_type)) = entries.iter().find(|(key, _)| key == "@type") {
                omni_typed_to_markdown(entries, node_type.as_str().unwrap_or(""))
            } else {
                omni_map_to_markdown(entries)
            }
        }
        OmniValue::Table { headers, rows } => {
            let string_rows = rows
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|cell| match cell {
                            OmniValue::String(text) => text.clone(),
                            OmniValue::Integer(integer) => integer.to_string(),
                            OmniValue::Float(float) => float.to_string(),
                            OmniValue::Bool(boolean) => {
                                if *boolean { "true" } else { "false" }.to_owned()
                            }
                            OmniValue::Null => String::new(),
                            _ => "\u{2026}".to_owned(),
                        })
                        .collect()
                })
                .collect();
            MdNode::Table {
                headers: headers.clone(),
                rows: string_rows,
            }
        }
    }
}

fn omni_typed_to_markdown(entries: &[(String, OmniValue)], node_type: &str) -> MdNode {
    match node_type {
        "heading" => {
            let level = entries
                .iter()
                .find(|(key, _)| key == "level")
                .and_then(|(_, value)| value.as_integer())
                .unwrap_or(1)
                .clamp(1, 6) as u8;
            let text = entries
                .iter()
                .find(|(key, _)| key == "text")
                .and_then(|(_, value)| value.as_str())
                .unwrap_or("")
                .to_owned();
            MdNode::Heading { level, text }
        }
        "paragraph" => {
            let text = entries
                .iter()
                .find(|(key, _)| key == "text")
                .and_then(|(_, value)| value.as_str())
                .unwrap_or("")
                .to_owned();
            MdNode::Paragraph {
                spans: vec![MdInline::Text(text)],
            }
        }
        "code_block" => {
            let lang = entries
                .iter()
                .find(|(key, _)| key == "lang")
                .and_then(|(_, value)| value.as_str())
                .map(str::to_owned);
            let content = entries
                .iter()
                .find(|(key, _)| key == "content")
                .and_then(|(_, value)| value.as_str())
                .unwrap_or("")
                .to_owned();
            MdNode::CodeBlock { lang, content }
        }
        "thematic_break" => MdNode::ThematicBreak,
        "block_quote" => {
            let children = entries
                .iter()
                .find(|(key, _)| key == "children")
                .and_then(|(_, value)| value.as_array())
                .map(|items| items.iter().map(omni_to_markdown).collect())
                .unwrap_or_default();
            MdNode::BlockQuote { children }
        }
        "list" => {
            let ordered = entries
                .iter()
                .find(|(key, _)| key == "ordered")
                .and_then(|(_, value)| value.as_bool())
                .unwrap_or(false);
            let items = entries
                .iter()
                .find(|(key, _)| key == "items")
                .and_then(|(_, value)| value.as_array())
                .map(|values| values.iter().map(omni_to_markdown).collect())
                .unwrap_or_default();
            MdNode::List { ordered, items }
        }
        "list_item" => {
            let text = entries
                .iter()
                .find(|(key, _)| key == "text")
                .and_then(|(_, value)| value.as_str())
                .unwrap_or("")
                .to_owned();
            MdNode::ListItem {
                children: vec![MdInline::Text(text)],
            }
        }
        _ => omni_map_to_markdown(entries),
    }
}

fn omni_map_to_markdown(entries: &[(String, OmniValue)]) -> MdNode {
    let mut children = Vec::new();
    for (key, value) in sorted_entries(entries) {
        if key.starts_with('@') {
            continue;
        }
        match value {
            OmniValue::String(text) => children.push(MdNode::Paragraph {
                spans: vec![
                    MdInline::Bold(key.to_string()),
                    MdInline::Text(format!(": {text}")),
                ],
            }),
            _ => {
                children.push(MdNode::Heading {
                    level: 2,
                    text: key.clone(),
                });
                children.push(omni_to_markdown(value));
            }
        }
    }
    MdNode::Document { children }
}
