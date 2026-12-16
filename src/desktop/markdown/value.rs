use super::inline::MdInline;

#[derive(Debug, Clone, PartialEq)]
pub struct MdMeta {
    pub domains: Option<String>,
    pub elements: Option<String>,
    pub variables: Option<String>,
    pub extra: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MdNode {
    Document {
        children: Vec<MdNode>,
    },
    Heading {
        level: u8,
        text: String,
    },
    Paragraph {
        spans: Vec<MdInline>,
    },
    List {
        ordered: bool,
        items: Vec<MdNode>,
    },
    ListItem {
        children: Vec<MdInline>,
    },
    CodeBlock {
        lang: Option<String>,
        content: String,
    },
    ThematicBreak,
    BlockQuote {
        children: Vec<MdNode>,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
}

impl MdNode {
    pub fn sections(&self) -> impl Iterator<Item = (&MdNode, &[MdNode])> {
        let children = match self {
            MdNode::Document { children } => children.as_slice(),
            _ => &[],
        };
        SectionIter { children, pos: 0 }
    }

    pub fn metadata(&self) -> Option<MdMeta> {
        let children = match self {
            MdNode::Document { children } => children.as_slice(),
            _ => return None,
        };

        let mut meta = MdMeta {
            domains: None,
            elements: None,
            variables: None,
            extra: Vec::new(),
        };
        let mut found = false;

        for node in children {
            let MdNode::Paragraph { spans } = node else {
                continue;
            };
            for span in spans {
                let MdInline::Bold(key) = span else { continue };
                let key_trimmed = key.trim_end_matches(':').trim();
                if let Some(value) = extract_meta_value(spans, key_trimmed) {
                    found = true;
                    match key_trimmed.to_lowercase().as_str() {
                        "domains" | "domain" => meta.domains = Some(value),
                        "elements" | "element" => meta.elements = Some(value),
                        "variables" | "systems" | "variables/systems" => {
                            meta.variables = Some(value)
                        }
                        _ => meta.extra.push((key_trimmed.to_owned(), value)),
                    }
                }
            }
        }

        if found { Some(meta) } else { None }
    }

    pub fn text_content(&self) -> String {
        let mut out = String::new();
        collect_text(self, &mut out);
        out
    }
}

fn collect_text(node: &MdNode, out: &mut String) {
    match node {
        MdNode::Document { children } | MdNode::BlockQuote { children } => {
            for child in children {
                collect_text(child, out);
            }
        }
        MdNode::Heading { text, .. } => {
            out.push_str(text);
            out.push('\n');
        }
        MdNode::Paragraph { spans } => {
            for span in spans {
                collect_inline_text(span, out);
            }
            out.push('\n');
        }
        MdNode::List { items, .. } => {
            for item in items {
                collect_text(item, out);
            }
        }
        MdNode::ListItem { children } => {
            for span in children {
                collect_inline_text(span, out);
            }
            out.push('\n');
        }
        MdNode::CodeBlock { content, .. } => {
            out.push_str(content);
            out.push('\n');
        }
        MdNode::Table { headers, rows } => {
            for h in headers {
                out.push_str(h);
                out.push(' ');
            }
            out.push('\n');
            for row in rows {
                for cell in row {
                    out.push_str(cell);
                    out.push(' ');
                }
                out.push('\n');
            }
        }
        MdNode::ThematicBreak => {}
    }
}

fn collect_inline_text(span: &MdInline, out: &mut String) {
    match span {
        MdInline::Text(s)
        | MdInline::Bold(s)
        | MdInline::Italic(s)
        | MdInline::Code(s)
        | MdInline::Math(s) => {
            out.push_str(s);
        }
        MdInline::Link { text, .. } => out.push_str(text),
        MdInline::Image { alt, .. } => out.push_str(alt),
    }
}

fn extract_meta_value(spans: &[MdInline], _key: &str) -> Option<String> {
    let mut found_bold = false;
    let mut value = String::new();
    for span in spans {
        match span {
            MdInline::Bold(_) if !found_bold => {
                found_bold = true;
            }
            MdInline::Text(t) if found_bold => {
                let trimmed = t.trim_start_matches([' ', ':']).trim();
                if !trimmed.is_empty() {
                    value.push_str(trimmed);
                }
                break;
            }
            _ => {}
        }
    }
    if value.is_empty() { None } else { Some(value) }
}

pub struct SectionIter<'a> {
    children: &'a [MdNode],
    pos: usize,
}

impl<'a> Iterator for SectionIter<'a> {
    type Item = (&'a MdNode, &'a [MdNode]);

    fn next(&mut self) -> Option<Self::Item> {
        while self.pos < self.children.len() {
            let node = &self.children[self.pos];
            if let MdNode::Heading { level: 2, .. } = node {
                let heading = node;
                let start = self.pos + 1;
                let mut end = start;
                while end < self.children.len() {
                    if let MdNode::Heading { level: 1 | 2, .. } = &self.children[end] {
                        break;
                    }
                    end += 1;
                }
                self.pos = end;
                return Some((heading, &self.children[start..end]));
            }
            self.pos += 1;
        }
        None
    }
}

#[cfg(any(feature = "html", feature = "pdf"))]
use crate::desktop::txt::parser::{Block, Span};

#[cfg(any(feature = "html", feature = "pdf"))]
pub(crate) fn to_formatted_text(node: MdNode) -> Block {
    match node {
        MdNode::Document { children } => Block::Document {
            children: children.into_iter().map(to_formatted_text).collect(),
        },
        MdNode::Heading { level, text } => Block::Heading { level, text },
        MdNode::Paragraph { spans } => Block::Paragraph {
            spans: spans.into_iter().map(span).collect(),
        },
        MdNode::List { ordered, items } => Block::List {
            ordered,
            items: items.into_iter().map(to_formatted_text).collect(),
        },
        MdNode::ListItem { children } => Block::ListItem {
            children: children.into_iter().map(span).collect(),
        },
        MdNode::CodeBlock { content, .. } => Block::Code { content },
        MdNode::ThematicBreak => Block::ThematicBreak,
        MdNode::BlockQuote { children } => Block::Quote {
            children: children.into_iter().map(to_formatted_text).collect(),
        },
        MdNode::Table { headers, rows } => Block::Table { headers, rows },
    }
}

#[cfg(any(feature = "html", feature = "pdf"))]
fn span(value: MdInline) -> Span {
    match value {
        MdInline::Text(text) | MdInline::Math(text) => Span::Text(text),
        MdInline::Bold(text) => Span::Bold(text),
        MdInline::Italic(text) => Span::Italic(text),
        MdInline::Code(text) => Span::Code(text),
        MdInline::Link { text, url } => Span::Link { text, url },
        MdInline::Image { alt, url } => Span::Image { alt, url },
    }
}
