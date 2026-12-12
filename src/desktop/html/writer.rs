//! HTML rendering helpers and node definitions.

/// Writer-side HTML node representation used by the serializer.
pub enum HtmlNode<'a> {
    Element {
        tag: &'a str,
        attrs: Vec<(&'a str, &'a str)>,
        children: Vec<HtmlNode<'a>>,
    },
    SelfClosing {
        tag: &'a str,
        attrs: Vec<(&'a str, &'a str)>,
    },
    Text(&'a str),
    Comment(&'a str),
    Doctype(&'a str),
    Raw(&'a str),
}

/// Serializes HTML writer nodes into a textual document fragment.
pub fn write_html(nodes: &[HtmlNode]) -> String {
    let mut out = String::new();
    for node in nodes {
        write_node(&mut out, node);
    }
    out
}

fn write_node(out: &mut String, node: &HtmlNode) {
    match node {
        HtmlNode::Element {
            tag,
            attrs,
            children,
        } => {
            out.push('<');
            out.push_str(tag);
            for (k, v) in attrs {
                out.push(' ');
                out.push_str(k);
                out.push_str("=\"");
                escape_attr(out, v);
                out.push('"');
            }
            out.push('>');
            for child in children {
                write_node(out, child);
            }
            out.push_str("</");
            out.push_str(tag);
            out.push('>');
        }
        HtmlNode::SelfClosing { tag, attrs } => {
            out.push('<');
            out.push_str(tag);
            for (k, v) in attrs {
                out.push(' ');
                out.push_str(k);
                out.push_str("=\"");
                escape_attr(out, v);
                out.push('"');
            }
            out.push_str(" />");
        }
        HtmlNode::Text(t) => escape_text(out, t),
        HtmlNode::Comment(c) => {
            out.push_str("<!--");
            out.push_str(c);
            out.push_str("-->");
        }
        HtmlNode::Doctype(d) => {
            out.push_str("<!DOCTYPE ");
            out.push_str(d);
            out.push('>');
        }
        HtmlNode::Raw(r) => out.push_str(r),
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

const OMNI_CSS: &str = include_str!("report.css");
const OMNI_JS: &str =
    "function omniToggleAll(open){document.querySelectorAll('details').forEach(d=>d.open=open);}";

/// Wraps an already serialized HTML body in the report template.
pub(crate) fn write_report_page(body_inner: &str) -> String {
    let nodes = [
        HtmlNode::Doctype("html"),
        HtmlNode::Raw("\n"),
        HtmlNode::Element {
            tag: "html",
            attrs: vec![],
            children: vec![
                HtmlNode::Raw("\n"),
                HtmlNode::Element {
                    tag: "head",
                    attrs: vec![],
                    children: vec![
                        HtmlNode::Raw("\n"),
                        HtmlNode::SelfClosing {
                            tag: "meta",
                            attrs: vec![("charset", "utf-8")],
                        },
                        HtmlNode::Raw("\n"),
                        HtmlNode::SelfClosing {
                            tag: "meta",
                            attrs: vec![
                                ("name", "viewport"),
                                ("content", "width=device-width, initial-scale=1"),
                            ],
                        },
                        HtmlNode::Raw("\n"),
                        HtmlNode::Element {
                            tag: "title",
                            attrs: vec![],
                            children: vec![HtmlNode::Text("omnifile output")],
                        },
                        HtmlNode::Raw("\n"),
                        HtmlNode::Element {
                            tag: "style",
                            attrs: vec![],
                            children: vec![HtmlNode::Raw(OMNI_CSS)],
                        },
                        HtmlNode::Raw("\n"),
                    ],
                },
                HtmlNode::Raw("\n"),
                HtmlNode::Element {
                    tag: "body",
                    attrs: vec![],
                    children: vec![
                        HtmlNode::Raw("\n"),
                        HtmlNode::Element {
                            tag: "div",
                            attrs: vec![("class", "omni-controls")],
                            children: vec![
                                HtmlNode::Element {
                                    tag: "button",
                                    attrs: vec![("onclick", "omniToggleAll(true)")],
                                    children: vec![HtmlNode::Text("Expand all")],
                                },
                                HtmlNode::Element {
                                    tag: "button",
                                    attrs: vec![("onclick", "omniToggleAll(false)")],
                                    children: vec![HtmlNode::Text("Collapse all")],
                                },
                            ],
                        },
                        HtmlNode::Raw("\n"),
                        HtmlNode::Element {
                            tag: "div",
                            attrs: vec![("class", "omni-root")],
                            children: vec![
                                HtmlNode::Raw("\n"),
                                HtmlNode::Raw(body_inner),
                                HtmlNode::Raw("\n"),
                            ],
                        },
                        HtmlNode::Raw("\n"),
                        HtmlNode::Element {
                            tag: "script",
                            attrs: vec![],
                            children: vec![HtmlNode::Raw(OMNI_JS)],
                        },
                        HtmlNode::Raw("\n"),
                    ],
                },
                HtmlNode::Raw("\n"),
            ],
        },
        HtmlNode::Raw("\n"),
    ];

    write_html(&nodes)
}

pub fn push_html_escaped(out: &mut String, text: &str) {
    escape_attr(out, text);
}

pub fn push_html_row(out: &mut String, label: &str, value: &str) {
    out.push_str("<tr><th>");
    push_html_escaped(out, label);
    out.push_str("</th><td>");
    push_html_escaped(out, value);
    out.push_str("</td></tr>\n");
}

/// Appends a string body that is safe in a quoted JavaScript literal.
pub fn push_js_escaped(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '\'' => out.push_str("\\u0027"),
            '"' => out.push_str("\\u0022"),
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\\' => out.push_str("\\\\"),
            c if c.is_ascii_control() || matches!(c, '\u{2028}' | '\u{2029}') => {
                out.push_str(&format!("\\u{:04x}", c as u32))
            }
            c => out.push(c),
        }
    }
}

pub(crate) fn push_fragment_escaped(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
}

pub(crate) fn wrap_tag(out: &mut String, tag: &str, body: impl FnOnce(&mut String)) {
    out.push('<');
    out.push_str(tag);
    out.push('>');
    body(out);
    out.push_str("</");
    out.push_str(tag);
    out.push('>');
}

pub(crate) fn is_void_html(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::value::OmniValue;

#[cfg(feature = "txt")]
pub(crate) fn write_from_plain_text(text: &str) -> Result<String, ConvertError> {
    if text.contains('\0') {
        return Err(ConvertError::structure(
            "HTML text cannot contain a NUL character",
        ));
    }
    let mut body = String::new();
    wrap_tag(&mut body, "pre", |out| {
        wrap_tag(out, "span", |out| push_fragment_escaped(out, text));
    });
    let page = write_report_page(&body);
    crate::desktop::html::validate_html(page.as_bytes())
        .map_err(|error| ConvertError::parse(format!("{:?}", error.kind)))?;
    Ok(page)
}

pub(crate) fn write_html_omni(value: &OmniValue) -> Result<String, ConvertError> {
    let out = render_omni_page(value);
    crate::desktop::html::validate_html(out.as_bytes())
        .map_err(|e| ConvertError::parse(format!("{:?}", e.kind)))?;
    Ok(out)
}

/// Renders a shared value into the HTML preview template.
pub(crate) fn render_omni_page(value: &OmniValue) -> String {
    let mut body = String::new();
    omni_write_node(value, &mut body, 0);
    write_report_page(&body)
}

fn omni_write_node(v: &OmniValue, out: &mut String, indent: usize) {
    match v {
        OmniValue::Map(entries) => {
            if entries.iter().any(|(k, _)| k == "@type") {
                omni_write_md_node(entries, out, indent);
                return;
            }

            let has_html_shape = entries
                .iter()
                .any(|(k, _)| k == "@tag" || k == "@attrs" || k == "@children");

            if !has_html_shape {
                omni_push_indent(out, indent);
                out.push_str("<details open><summary>Object (");
                out.push_str(&entries.len().to_string());
                out.push_str(" keys)</summary><div><table>\n");
                omni_push_indent(out, indent + 2);
                out.push_str("<thead><tr><th>key</th><th>value</th></tr></thead>\n");
                omni_push_indent(out, indent + 2);
                out.push_str("<tbody>\n");
                for (k, v) in entries {
                    omni_push_indent(out, indent + 2);
                    out.push_str("<tr><td>");
                    out.push_str(&omni_escape_html(k));
                    out.push_str("</td><td>");
                    if let Some(s) = omni_scalar_to_text(v) {
                        out.push_str(&omni_escape_html(&s));
                        out.push_str("</td></tr>\n");
                    } else {
                        out.push('\n');
                        omni_write_node(v, out, indent + 6);
                        omni_push_indent(out, indent + 2);
                        out.push_str("</td></tr>\n");
                    }
                }
                omni_push_indent(out, indent + 2);
                out.push_str("</tbody>\n");
                omni_push_indent(out, indent);
                out.push_str("</table></div></details>\n");
                return;
            }

            let tag = entries
                .iter()
                .find(|(k, _)| k == "@tag")
                .and_then(|(_, v)| v.as_str())
                .unwrap_or("div");
            let attrs = entries
                .iter()
                .find(|(k, _)| k == "@attrs")
                .and_then(|(_, v)| v.as_map());
            let children = entries
                .iter()
                .find(|(k, _)| k == "@children")
                .and_then(|(_, v)| v.as_array());

            omni_push_indent(out, indent);
            out.push('<');
            out.push_str(tag);

            if let Some(attr_list) = attrs {
                for (ak, av) in attr_list {
                    out.push(' ');
                    out.push_str(ak);
                    out.push_str("=\"");
                    out.push_str(&omni_escape_html(av.as_str().unwrap_or("")));
                    out.push('"');
                }
            }

            let child_list: &[OmniValue] = children.unwrap_or(&[]);
            if crate::desktop::html::writer::is_void_html(tag) {
                out.push_str(">\n");
                return;
            }

            out.push('>');
            if child_list.len() == 1
                && let OmniValue::String(s) = &child_list[0]
            {
                out.push_str(&omni_escape_html(s));
                out.push_str("</");
                out.push_str(tag);
                out.push_str(">\n");
                return;
            }
            if !child_list.is_empty() {
                out.push('\n');
                for child in child_list {
                    omni_write_node(child, out, indent + 2);
                }
                omni_push_indent(out, indent);
            }
            out.push_str("</");
            out.push_str(tag);
            out.push_str(">\n");
        }
        OmniValue::Array(items) => {
            omni_push_indent(out, indent);
            out.push_str("<details open><summary>Array (");
            out.push_str(&items.len().to_string());
            out.push_str(" items)</summary><div><ul>\n");
            for item in items {
                omni_push_indent(out, indent + 2);
                out.push_str("<li>");
                if let OmniValue::String(s) = item {
                    out.push_str(&omni_escape_html(s));
                } else {
                    out.push('\n');
                    omni_write_node(item, out, indent + 4);
                    omni_push_indent(out, indent + 2);
                }
                out.push_str("</li>\n");
            }
            omni_push_indent(out, indent);
            out.push_str("</ul></div></details>\n");
        }
        OmniValue::Table { headers, rows } => {
            omni_push_indent(out, indent);
            out.push_str("<details open><summary>Table (");
            out.push_str(&rows.len().to_string());
            out.push_str(" rows)</summary><div><table>\n");
            omni_push_indent(out, indent + 2);
            out.push_str("<thead><tr>");
            for h in headers {
                out.push_str("<th>");
                out.push_str(&omni_escape_html(h));
                out.push_str("</th>");
            }
            out.push_str("</tr></thead>\n");
            omni_push_indent(out, indent + 2);
            out.push_str("<tbody>\n");
            for row in rows {
                omni_push_indent(out, indent + 4);
                out.push_str("<tr>");
                for cell in row {
                    out.push_str("<td>");
                    if let Some(text) = omni_scalar_to_text(cell) {
                        out.push_str(&omni_escape_html(&text));
                    } else {
                        out.push('\n');
                        omni_write_node(cell, out, indent + 6);
                        omni_push_indent(out, indent + 4);
                    }
                    out.push_str("</td>");
                }
                out.push_str("</tr>\n");
            }
            omni_push_indent(out, indent + 2);
            out.push_str("</tbody>\n");
            omni_push_indent(out, indent);
            out.push_str("</table></div></details>\n");
        }
        OmniValue::String(s) => {
            omni_push_indent(out, indent);
            out.push_str("<p>");
            out.push_str(&omni_escape_html(s));
            out.push_str("</p>\n");
        }
        OmniValue::Null => {}
        OmniValue::Bool(b) => {
            omni_push_indent(out, indent);
            out.push_str("<span>");
            out.push_str(if *b { "true" } else { "false" });
            out.push_str("</span>\n");
        }
        OmniValue::Integer(n) => {
            omni_push_indent(out, indent);
            out.push_str("<span>");
            out.push_str(&n.to_string());
            out.push_str("</span>\n");
        }
        OmniValue::Float(f) => {
            omni_push_indent(out, indent);
            out.push_str("<span>");
            out.push_str(&format!("{}", f));
            out.push_str("</span>\n");
        }
    }
}

fn omni_write_md_node(entries: &[(String, OmniValue)], out: &mut String, indent: usize) {
    let node_type = entries
        .iter()
        .find(|(k, _)| k == "@type")
        .and_then(|(_, v)| v.as_str())
        .unwrap_or("");

    match node_type {
        "heading" => {
            let level = entries
                .iter()
                .find(|(k, _)| k == "level")
                .and_then(|(_, v)| v.as_integer())
                .unwrap_or(1)
                .clamp(1, 6);
            let text = entries
                .iter()
                .find(|(k, _)| k == "text")
                .and_then(|(_, v)| v.as_str())
                .unwrap_or("");
            omni_push_indent(out, indent);
            out.push_str(&format!("<h{}>", level));
            out.push_str(&omni_escape_html(text));
            out.push_str(&format!("</h{}>\n", level));
        }
        "paragraph" => {
            let text = entries
                .iter()
                .find(|(k, _)| k == "text")
                .and_then(|(_, v)| v.as_str())
                .unwrap_or("");
            omni_push_indent(out, indent);
            out.push_str("<p>");
            out.push_str(&omni_escape_html(text));
            out.push_str("</p>\n");
        }
        "list" => {
            let ordered = entries
                .iter()
                .find(|(k, _)| k == "ordered")
                .and_then(|(_, v)| v.as_bool())
                .unwrap_or(false);
            let items = entries
                .iter()
                .find(|(k, _)| k == "items")
                .and_then(|(_, v)| v.as_array())
                .unwrap_or(&[]);
            omni_push_indent(out, indent);
            out.push_str(if ordered { "<ol>\n" } else { "<ul>\n" });
            for item in items {
                omni_write_node(item, out, indent + 2);
            }
            omni_push_indent(out, indent);
            out.push_str(if ordered { "</ol>\n" } else { "</ul>\n" });
        }
        "list_item" => {
            let text = entries
                .iter()
                .find(|(k, _)| k == "text")
                .and_then(|(_, v)| v.as_str())
                .unwrap_or("");
            omni_push_indent(out, indent);
            out.push_str("<li>");
            out.push_str(&omni_escape_html(text));
            out.push_str("</li>\n");
        }
        "block_quote" => {
            let children = entries
                .iter()
                .find(|(k, _)| k == "children")
                .and_then(|(_, v)| v.as_array())
                .unwrap_or(&[]);
            omni_push_indent(out, indent);
            out.push_str("<blockquote>\n");
            for child in children {
                omni_write_node(child, out, indent + 2);
            }
            omni_push_indent(out, indent);
            out.push_str("</blockquote>\n");
        }
        "code_block" => {
            let lang = entries
                .iter()
                .find(|(k, _)| k == "lang")
                .and_then(|(_, v)| v.as_str())
                .unwrap_or("");
            let content = entries
                .iter()
                .find(|(k, _)| k == "content")
                .and_then(|(_, v)| v.as_str())
                .unwrap_or("");
            omni_push_indent(out, indent);
            out.push_str(&format!("<pre><code class=\"language-{}\">", lang));
            out.push_str(&omni_escape_html(content));
            out.push_str("</code></pre>\n");
        }
        "thematic_break" => {
            omni_push_indent(out, indent);
            out.push_str("<hr>\n");
        }
        _ => {
            omni_push_indent(out, indent);
            out.push_str("<div>");
            out.push_str(node_type);
            out.push_str("</div>\n");
        }
    }
}

fn omni_escape_html(text: &str) -> String {
    let mut out = String::new();
    push_html_escaped(&mut out, text);
    out
}

fn omni_push_indent(out: &mut String, n: usize) {
    for _ in 0..n {
        out.push(' ');
    }
}

fn omni_scalar_to_text(v: &OmniValue) -> Option<String> {
    match v {
        OmniValue::String(s) => Some(s.clone()),
        OmniValue::Bool(b) => Some(if *b {
            "true".to_owned()
        } else {
            "false".to_owned()
        }),
        OmniValue::Integer(n) => Some(n.to_string()),
        OmniValue::Float(f) => Some(f.to_string()),
        OmniValue::Null => Some(String::new()),
        _ => None,
    }
}

/// Renders a single HTML comment node into textual HTML.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::render_html_comment;
///
/// let comment = render_html_comment("generated by omnifile");
/// assert!(comment.contains("generated by omnifile"));
/// assert!(comment.contains("<!--"));
/// ```
pub fn render_html_comment(text: &str) -> String {
    crate::desktop::html::writer::write_html(&[crate::desktop::html::writer::HtmlNode::Comment(
        text,
    )])
}

use crate::desktop::txt::parser::{Block, Span};
pub(crate) fn render_rich_fragment(out: &mut String, node: &Block) {
    match node {
        Block::Document { children } => {
            for child in children {
                render_rich_fragment(out, child);
                out.push('\n');
            }
        }
        Block::Heading { level, text } => wrap_tag(out, &format!("h{level}"), |buf| {
            push_fragment_escaped(buf, text)
        }),
        Block::Paragraph { spans } => wrap_tag(out, "p", |buf| inline(buf, spans)),
        Block::List { ordered, items } => {
            wrap_tag(out, if *ordered { "ol" } else { "ul" }, |buf| {
                for item in items {
                    render_rich_fragment(buf, item);
                }
            })
        }
        Block::ListItem { children } => wrap_tag(out, "li", |buf| inline(buf, children)),
        Block::CodeBlock { content, .. } => wrap_tag(out, "pre", |buf| {
            wrap_tag(buf, "code", |buf| push_fragment_escaped(buf, content))
        }),
        Block::ThematicBreak => out.push_str("<hr>"),
        Block::BlockQuote { children } => wrap_tag(out, "blockquote", |buf| {
            for child in children {
                render_rich_fragment(buf, child);
            }
        }),
        Block::Table { headers, rows } => wrap_tag(out, "table", |buf| {
            wrap_tag(buf, "thead", |buf| row(buf, "th", headers));
            wrap_tag(buf, "tbody", |buf| {
                for cells in rows {
                    row(buf, "td", cells);
                }
            });
        }),
    }
}

fn row(out: &mut String, tag: &str, cells: &[String]) {
    wrap_tag(out, "tr", |buf| {
        for cell in cells {
            wrap_tag(buf, tag, |buf| push_fragment_escaped(buf, cell));
        }
    });
}

fn safe_url(url: &str) -> bool {
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    match url.split_once(':') {
        Some((scheme, _)) => ["http", "https", "mailto"]
            .iter()
            .any(|s| scheme.eq_ignore_ascii_case(s)),
        None => true,
    }
}

fn inline(out: &mut String, spans: &[Span]) {
    for span in spans {
        match span {
            Span::Text(text) => push_fragment_escaped(out, text),
            Span::Bold(text) => wrap_tag(out, "strong", |buf| push_fragment_escaped(buf, text)),
            Span::Italic(text) => wrap_tag(out, "em", |buf| push_fragment_escaped(buf, text)),
            Span::Code(text) => wrap_tag(out, "code", |buf| push_fragment_escaped(buf, text)),
            Span::Link { text, url } if safe_url(url) => {
                out.push_str("<a href=\"");
                push_fragment_escaped(out, url);
                out.push_str("\">");
                push_fragment_escaped(out, text);
                out.push_str("</a>");
            }
            Span::Image { alt, url } if safe_url(url) => {
                out.push_str("<img src=\"");
                push_fragment_escaped(out, url);
                out.push_str("\" alt=\"");
                push_fragment_escaped(out, alt);
                out.push_str("\">");
            }
            Span::Link { text, .. } => push_fragment_escaped(out, text),
            Span::Image { alt, .. } => push_fragment_escaped(out, alt),
        }
    }
}
