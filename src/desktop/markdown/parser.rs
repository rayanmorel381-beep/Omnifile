//! Markdown block parser implementation and validation logic.

use super::error::{MdError, MdErrorKind};
use super::inline::{MdInline, parse_inline};
use super::lexer::{LineCursor, MdLine};
use super::value::MdNode;

/// Default maximum nesting depth accepted by the Markdown parser.
pub const DEFAULT_MAX_MD_DEPTH: usize = 64;

/// Resource limits used to bound Markdown parsing on large or adversarial input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MdLimits {
    /// Maximum nesting depth allowed for nested block structures.
    pub max_depth: usize,
    /// Maximum allowed length for a single source line.
    pub max_line_len: usize,
    /// Maximum number of items allowed in a single list.
    pub max_list_len: usize,
    /// Maximum total node count accepted during the parse.
    pub max_node_count: usize,
}

/// Conservative default limits for Markdown parsing and validation.
pub const DEFAULT_MD_LIMITS: MdLimits = MdLimits {
    max_depth: DEFAULT_MAX_MD_DEPTH,
    max_line_len: 64 * 1024,
    max_list_len: 16 * 1024,
    max_node_count: 128 * 1024,
};

/// Stateful Markdown parser configured through [`MdLimits`].
pub struct MdParser<'a> {
    cursor: LineCursor<'a>,
    limits: MdLimits,
    nodes_seen: usize,
}

impl<'a> MdParser<'a> {
    /// Creates a parser with [`DEFAULT_MD_LIMITS`].
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self {
            cursor: LineCursor::new(bytes),
            limits: DEFAULT_MD_LIMITS,
            nodes_seen: 0,
        }
    }

    /// Replaces the full parser limit set.
    pub const fn limits(mut self, limits: MdLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Overrides only the maximum nested block depth.
    pub const fn max_depth(mut self, max_depth: usize) -> Self {
        self.limits.max_depth = max_depth;
        self
    }

    /// Parses the Markdown document into a format-specific AST.
    pub fn parse(mut self) -> Result<MdNode, MdError> {
        let children = self.parse_blocks(0)?;
        Ok(MdNode::Document { children })
    }

    /// Validates Markdown structure without retaining the resulting AST.
    pub fn validate(mut self) -> Result<(), MdError> {
        self.parse_blocks(0)?;
        Ok(())
    }

    fn tick_node(&mut self) -> Result<(), MdError> {
        self.nodes_seen = self.nodes_seen.saturating_add(1);
        if self.nodes_seen > self.limits.max_node_count {
            return Err(MdError::new(
                MdErrorKind::MaxNodeCountExceeded,
                self.cursor.position(),
            ));
        }
        Ok(())
    }

    fn check_line_len(&self, line: &MdLine<'_>) -> Result<(), MdError> {
        if line.content.len() > self.limits.max_line_len {
            return Err(MdError::new(
                MdErrorKind::MaxLineLengthExceeded,
                line.offset,
            ));
        }
        Ok(())
    }

    fn parse_blocks(&mut self, depth: usize) -> Result<Vec<MdNode>, MdError> {
        if depth > self.limits.max_depth {
            return Err(MdError::new(
                MdErrorKind::MaxDepthExceeded,
                self.cursor.position(),
            ));
        }
        let mut nodes = Vec::new();

        while let Some(line) = self.cursor.peek_line()? {
            self.check_line_len(&line)?;
            let trimmed = line.content.trim();

            if trimmed.is_empty() {
                self.cursor.advance_line();
                continue;
            }

            if is_thematic_break(trimmed) {
                self.tick_node()?;
                self.cursor.advance_line();
                nodes.push(MdNode::ThematicBreak);
                continue;
            }

            if is_atx_heading(trimmed) {
                nodes.push(self.parse_heading(line)?);
                continue;
            }

            if is_fenced_code_start(trimmed) {
                nodes.push(self.parse_fenced_code(line)?);
                continue;
            }

            if trimmed.starts_with('>') {
                nodes.push(self.parse_block_quote(depth)?);
                continue;
            }

            if is_list_item(trimmed) {
                nodes.push(self.parse_list(depth)?);
                continue;
            }

            if is_table_row(trimmed) {
                nodes.push(self.parse_table()?);
                continue;
            }

            nodes.push(self.parse_paragraph()?);
        }

        Ok(nodes)
    }

    fn parse_heading(&mut self, line: MdLine<'_>) -> Result<MdNode, MdError> {
        self.tick_node()?;
        let trimmed = line.content.trim();
        let bytes = trimmed.as_bytes();
        let mut level = 0u8;
        while (level as usize) < bytes.len() && bytes[level as usize] == b'#' {
            level += 1;
        }
        self.cursor.advance_line();
        let content = if (level as usize) < bytes.len() {
            trimmed[level as usize..]
                .trim()
                .trim_end_matches(['#', ' '])
                .to_owned()
        } else {
            String::new()
        };
        Ok(MdNode::Heading {
            level: level.min(6),
            text: content,
        })
    }

    fn parse_fenced_code(&mut self, line: MdLine<'_>) -> Result<MdNode, MdError> {
        self.tick_node()?;
        let trimmed = line.content.trim();
        let fence_char = trimmed.as_bytes()[0];
        let mut fence_len = 0usize;
        while fence_len < trimmed.len() && trimmed.as_bytes()[fence_len] == fence_char {
            fence_len += 1;
        }
        let lang_raw = trimmed[fence_len..].trim();
        let lang = if lang_raw.is_empty() {
            None
        } else {
            Some(lang_raw.to_owned())
        };

        self.cursor.advance_line();
        let mut lines: Vec<String> = Vec::new();

        loop {
            let Some(inner) = self.cursor.peek_line()? else {
                return Err(MdError::new(
                    MdErrorKind::UnterminatedCodeBlock,
                    line.offset,
                ));
            };
            self.check_line_len(&inner)?;
            let inner_trimmed = inner.content.trim();
            if is_closing_fence(inner_trimmed, fence_char, fence_len) {
                self.cursor.advance_line();
                break;
            }
            lines.push(inner.content.to_owned());
            self.cursor.advance_line();
        }

        Ok(MdNode::CodeBlock {
            lang,
            content: lines.join("\n"),
        })
    }

    fn parse_block_quote(&mut self, depth: usize) -> Result<MdNode, MdError> {
        self.tick_node()?;
        if depth + 1 > self.limits.max_depth {
            return Err(MdError::new(
                MdErrorKind::MaxDepthExceeded,
                self.cursor.position(),
            ));
        }
        let mut inner_lines: Vec<String> = Vec::new();

        while let Some(line) = self.cursor.peek_line()? {
            let trimmed = line.content.trim();
            if !trimmed.starts_with('>') {
                break;
            }
            self.check_line_len(&line)?;
            self.cursor.advance_line();
            let inner = if trimmed.len() > 1 && trimmed.as_bytes()[1] == b' ' {
                &trimmed[2..]
            } else if trimmed.len() > 1 {
                &trimmed[1..]
            } else {
                ""
            };
            inner_lines.push(inner.to_owned());
        }

        let joined = inner_lines.join("\n");
        let inner_bytes = joined.as_bytes();
        let mut inner_parser = MdParser::new(inner_bytes);
        inner_parser.limits = self.limits;
        inner_parser.limits.max_depth = self.limits.max_depth.saturating_sub(depth + 1);
        let children = inner_parser.parse_blocks(0)?;
        Ok(MdNode::BlockQuote { children })
    }

    fn parse_list(&mut self, depth: usize) -> Result<MdNode, MdError> {
        self.tick_node()?;
        if depth + 1 > self.limits.max_depth {
            return Err(MdError::new(
                MdErrorKind::MaxDepthExceeded,
                self.cursor.position(),
            ));
        }

        let first_line = self.cursor.peek_line()?.unwrap();
        let ordered = is_ordered_list_item(first_line.content.trim());
        let mut items: Vec<MdNode> = Vec::new();
        let mut count = 0usize;

        while let Some(line) = self.cursor.peek_line()? {
            let trimmed = line.content.trim();
            if trimmed.is_empty() {
                break;
            }
            if !is_list_item(trimmed) && line.indent < 2 {
                break;
            }
            self.check_line_len(&line)?;
            self.tick_node()?;
            self.cursor.advance_line();

            let item_text = strip_list_marker(trimmed);
            let children = parse_inline(item_text, line.offset)?;
            items.push(MdNode::ListItem { children });

            count = count.saturating_add(1);
            if count > self.limits.max_list_len {
                return Err(MdError::new(
                    MdErrorKind::MaxListLengthExceeded,
                    line.offset,
                ));
            }
        }

        Ok(MdNode::List { ordered, items })
    }

    fn parse_table(&mut self) -> Result<MdNode, MdError> {
        self.tick_node()?;
        let mut headers: Vec<String> = Vec::new();
        let mut rows: Vec<Vec<String>> = Vec::new();
        let mut first = true;
        let mut separator_seen = false;

        while let Some(line) = self.cursor.peek_line()? {
            let trimmed = line.content.trim();
            if !is_table_row(trimmed) {
                break;
            }
            self.check_line_len(&line)?;
            self.tick_node()?;
            self.cursor.advance_line();

            if is_table_separator(trimmed) {
                separator_seen = true;
                continue;
            }

            let cells: Vec<String> = split_table_row(trimmed);
            if first {
                headers = cells;
                first = false;
            } else if separator_seen {
                rows.push(cells);
            }
        }

        Ok(MdNode::Table { headers, rows })
    }

    fn parse_paragraph(&mut self) -> Result<MdNode, MdError> {
        self.tick_node()?;
        let mut text_lines: Vec<String> = Vec::new();

        while let Some(line) = self.cursor.peek_line()? {
            let trimmed = line.content.trim();
            if trimmed.is_empty()
                || is_atx_heading(trimmed)
                || is_fenced_code_start(trimmed)
                || is_thematic_break(trimmed)
                || trimmed.starts_with('>')
                || is_list_item(trimmed)
                || is_table_row(trimmed)
            {
                break;
            }
            self.check_line_len(&line)?;
            text_lines.push(trimmed.to_owned());
            self.cursor.advance_line();
        }

        let full = text_lines.join(" ");
        let spans = parse_inline(&full, 0)?;
        Ok(MdNode::Paragraph { spans })
    }
}

fn is_thematic_break(trimmed: &str) -> bool {
    let bytes = trimmed.as_bytes();
    if bytes.len() < 3 {
        return false;
    }
    let c = bytes[0];
    if c != b'-' && c != b'*' && c != b'_' {
        return false;
    }
    let mut count = 0usize;
    for &b in bytes {
        if b == c {
            count += 1;
        } else if b != b' ' {
            return false;
        }
    }
    count >= 3
}

fn is_atx_heading(trimmed: &str) -> bool {
    trimmed.starts_with('#')
}

fn is_fenced_code_start(trimmed: &str) -> bool {
    let bytes = trimmed.as_bytes();
    if bytes.len() < 3 {
        return false;
    }
    let c = bytes[0];
    if c != b'`' && c != b'~' {
        return false;
    }
    let mut count = 0usize;
    while count < bytes.len() && bytes[count] == c {
        count += 1;
    }
    count >= 3
}

fn is_closing_fence(trimmed: &str, fence_char: u8, fence_len: usize) -> bool {
    let bytes = trimmed.as_bytes();
    if bytes.len() < fence_len {
        return false;
    }
    let mut count = 0usize;
    while count < bytes.len() && bytes[count] == fence_char {
        count += 1;
    }
    count >= fence_len && trimmed[count..].trim().is_empty()
}

fn is_list_item(trimmed: &str) -> bool {
    let bytes = trimmed.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    if matches!(bytes[0], b'-' | b'*' | b'+') {
        return bytes.len() == 1 || bytes[1] == b' ';
    }
    is_ordered_list_item(trimmed)
}

fn is_ordered_list_item(trimmed: &str) -> bool {
    let bytes = trimmed.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() && bytes[idx].is_ascii_digit() {
        idx += 1;
    }
    if idx > 0 && idx < bytes.len() && (bytes[idx] == b'.' || bytes[idx] == b')') {
        return idx + 1 == bytes.len() || bytes[idx + 1] == b' ';
    }
    false
}

fn ordered_list_number(trimmed: &str) -> Option<usize> {
    let bytes = trimmed.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() && bytes[idx].is_ascii_digit() {
        idx += 1;
    }
    if idx == 0 || idx >= bytes.len() || !(bytes[idx] == b'.' || bytes[idx] == b')') {
        return None;
    }
    trimmed[..idx].parse().ok()
}

fn strip_list_marker(trimmed: &str) -> &str {
    let bytes = trimmed.as_bytes();
    if bytes.is_empty() {
        return "";
    }
    if matches!(bytes[0], b'-' | b'*' | b'+') {
        return if bytes.len() > 2 {
            trimmed[2..].trim_start()
        } else {
            ""
        };
    }
    let mut idx = 0usize;
    while idx < bytes.len() && bytes[idx].is_ascii_digit() {
        idx += 1;
    }
    if idx < bytes.len() && (bytes[idx] == b'.' || bytes[idx] == b')') {
        idx += 1;
        return if idx < bytes.len() {
            trimmed[idx..].trim_start()
        } else {
            ""
        };
    }
    trimmed
}

fn is_table_row(trimmed: &str) -> bool {
    trimmed.starts_with('|')
}

fn is_table_separator(trimmed: &str) -> bool {
    trimmed
        .trim_matches(|c: char| c == '|' || c == '-' || c == ':' || c == ' ')
        .is_empty()
        && trimmed.contains('-')
}

fn split_table_row(trimmed: &str) -> Vec<String> {
    let inner = trimmed.trim_matches('|');
    inner.split('|').map(|s| s.trim().to_owned()).collect()
}

/// Parses Markdown input using [`DEFAULT_MD_LIMITS`].
pub fn parse_md(bytes: &[u8]) -> Result<MdNode, MdError> {
    MdParser::new(bytes).parse()
}

/// Performs fast Markdown validation without keeping the parsed AST.
pub fn validate_md(bytes: &[u8]) -> Result<(), MdError> {
    MdParser::new(bytes).validate()
}

/// Reads and parses a Markdown file from disk.
pub fn parse_md_file(path: &std::path::Path) -> Result<MdNode, MdError> {
    let bytes = std::fs::read(path).map_err(|_| MdError::new(MdErrorKind::IoError, 0))?;
    parse_md(&bytes)
}

/// Performs stricter Markdown validation, including extra heading and table rules.
pub fn strict_validate_md(bytes: &[u8]) -> Result<(), MdError> {
    MdParser::new(bytes).validate()?;
    let text =
        core::str::from_utf8(bytes).map_err(|_| MdError::new(MdErrorKind::InvalidUtf8, 0))?;
    if text.trim().is_empty() {
        return Err(MdError::new(MdErrorKind::Eof, 0));
    }

    let lines: Vec<&str> = text.lines().collect();
    let mut previous_heading_level = 0usize;
    let mut next_ordered_number: Option<usize> = None;
    let mut idx = 0usize;

    while idx < lines.len() {
        let trimmed = lines[idx].trim_start();
        let offset = offset_for_line(text, idx);

        if trimmed.starts_with('#') {
            let level = trimmed.bytes().take_while(|&b| b == b'#').count();
            if level == 0 || level > 6 {
                return Err(MdError::new(MdErrorKind::InvalidHeading, offset));
            }
            if trimmed.len() > level && !trimmed.as_bytes()[level].is_ascii_whitespace() {
                return Err(MdError::new(MdErrorKind::InvalidHeading, offset));
            }
            if previous_heading_level > 0 && level > previous_heading_level + 1 {
                return Err(MdError::new(MdErrorKind::InvalidHeading, offset));
            }
            previous_heading_level = level;
        }

        let trimmed_line = lines[idx].trim();
        if let Some(number) = ordered_list_number(trimmed_line) {
            match next_ordered_number {
                Some(expected) if number != expected => {
                    return Err(MdError::new(MdErrorKind::InvalidList, offset));
                }
                _ => next_ordered_number = Some(number + 1),
            }
        } else if !trimmed_line.is_empty() {
            next_ordered_number = None;
        }

        if is_table_row(trimmed_line)
            && idx + 1 < lines.len()
            && is_table_separator(lines[idx + 1].trim())
        {
            let expected_columns = split_table_row(trimmed_line).len();
            idx += 2;
            while idx < lines.len() && is_table_row(lines[idx].trim()) {
                if split_table_row(lines[idx].trim()).len() != expected_columns {
                    return Err(MdError::new(
                        MdErrorKind::InvalidTable,
                        offset_for_line(text, idx),
                    ));
                }
                idx += 1;
            }
            continue;
        }

        idx += 1;
    }

    Ok(())
}

fn offset_for_line(text: &str, target_line: usize) -> usize {
    let mut offset = 0usize;
    for (idx, line) in text.lines().enumerate() {
        if idx == target_line {
            return offset;
        }
        offset = offset.saturating_add(line.len() + 1);
    }
    offset
}

impl<'a> MdParser<'a> {
    /// Alias for setting the parser’s resource limits.
    pub const fn with_limits(self, limits: MdLimits) -> Self {
        self.limits(limits)
    }

    /// Alias for overriding the nesting limit.
    pub const fn with_max_depth(self, max_depth: usize) -> Self {
        self.max_depth(max_depth)
    }
}

/// Parses Markdown with explicit resource limits.
pub fn parse_md_with_limits(bytes: &[u8], limits: MdLimits) -> Result<MdNode, MdError> {
    MdParser::new(bytes).with_limits(limits).parse()
}

/// Parses Markdown with a caller-provided maximum nesting depth.
pub fn parse_md_with_max_depth(bytes: &[u8], max_depth: usize) -> Result<MdNode, MdError> {
    MdParser::new(bytes).with_max_depth(max_depth).parse()
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::value::OmniValue;

pub(crate) fn parse_markdown_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    crate::desktop::markdown::validate_md(input).map_err(|error| {
        let pos = error.line_column(input);
        ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
    })?;
    let node = crate::desktop::markdown::parser::MdParser::new(input)
        .limits(crate::desktop::markdown::parser::DEFAULT_MD_LIMITS)
        .parse()
        .map_err(|error| {
            let pos = error.line_column(input);
            ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
        })?;
    Ok(convert_markdown_node(node))
}

pub(crate) fn validate_markdown_omni(input: &[u8]) -> Result<(), ConvertError> {
    crate::desktop::markdown::validate_md(input).map_err(|error| {
        let pos = error.line_column(input);
        ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
    })
}

pub(crate) fn convert_markdown_node(node: MdNode) -> OmniValue {
    match node {
        MdNode::Document { children } => {
            OmniValue::Array(children.into_iter().map(convert_markdown_node).collect())
        }
        MdNode::Heading { level, text } => OmniValue::Map(vec![
            ("@type".to_owned(), OmniValue::String("heading".to_owned())),
            ("level".to_owned(), OmniValue::Integer(level as i64)),
            ("text".to_owned(), OmniValue::String(text)),
        ]),
        MdNode::Paragraph { spans } => OmniValue::Map(vec![
            (
                "@type".to_owned(),
                OmniValue::String("paragraph".to_owned()),
            ),
            (
                "text".to_owned(),
                OmniValue::String(markdown_inline_text(&spans)),
            ),
        ]),
        MdNode::List { ordered, items } => OmniValue::Map(vec![
            ("@type".to_owned(), OmniValue::String("list".to_owned())),
            ("ordered".to_owned(), OmniValue::Bool(ordered)),
            (
                "items".to_owned(),
                OmniValue::Array(items.into_iter().map(convert_markdown_node).collect()),
            ),
        ]),
        MdNode::ListItem { children } => OmniValue::Map(vec![
            (
                "@type".to_owned(),
                OmniValue::String("list_item".to_owned()),
            ),
            (
                "text".to_owned(),
                OmniValue::String(markdown_inline_text(&children)),
            ),
        ]),
        MdNode::CodeBlock { lang, content } => OmniValue::Map(vec![
            (
                "@type".to_owned(),
                OmniValue::String("code_block".to_owned()),
            ),
            (
                "lang".to_owned(),
                match lang {
                    Some(language) => OmniValue::String(language),
                    None => OmniValue::Null,
                },
            ),
            ("content".to_owned(), OmniValue::String(content)),
        ]),
        MdNode::ThematicBreak => OmniValue::Map(vec![(
            "@type".to_owned(),
            OmniValue::String("thematic_break".to_owned()),
        )]),
        MdNode::BlockQuote { children } => OmniValue::Map(vec![
            (
                "@type".to_owned(),
                OmniValue::String("block_quote".to_owned()),
            ),
            (
                "children".to_owned(),
                OmniValue::Array(children.into_iter().map(convert_markdown_node).collect()),
            ),
        ]),
        MdNode::Table { headers, rows } => OmniValue::Table {
            headers,
            rows: rows
                .into_iter()
                .map(|row| row.into_iter().map(OmniValue::String).collect())
                .collect(),
        },
    }
}

fn markdown_inline_text(spans: &[MdInline]) -> String {
    let mut out = String::new();
    for span in spans {
        match span {
            MdInline::Text(text)
            | MdInline::Bold(text)
            | MdInline::Italic(text)
            | MdInline::Code(text)
            | MdInline::Math(text) => out.push_str(text),
            MdInline::Link { text, .. } => out.push_str(text),
            MdInline::Image { alt, .. } => out.push_str(alt),
        }
    }
    out
}

/// Extracts convention-based Markdown metadata when present in the document.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::markdown_metadata;
///
/// let md = br#"**Domains:** billing"#;
/// let meta = markdown_metadata(md)?.expect("metadata expected");
/// assert_eq!(meta.domains.as_deref(), Some("billing"));
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn markdown_metadata(
    input: &[u8],
) -> Result<Option<crate::desktop::markdown::MdMeta>, ConvertError> {
    let node = crate::desktop::markdown::parse_md(input)
        .map_err(|e| ConvertError::parse(format!("{:?}", e.kind)))?;
    Ok(node.metadata())
}

/// Extracts second-level Markdown sections together with their flattened body text.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::markdown_sections;
///
/// let md = br#"## Intro
/// Hello
///
/// ## Details
/// More text"#;
/// let sections = markdown_sections(md)?;
///
/// assert_eq!(sections.len(), 1);
/// assert!(sections[0].0.contains("Intro"));
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn markdown_sections(input: &[u8]) -> Result<Vec<(String, Vec<String>)>, ConvertError> {
    let node = crate::desktop::markdown::parse_md(input)
        .map_err(|e| ConvertError::parse(format!("{:?}", e.kind)))?;
    let sections: Vec<(String, Vec<String>)> = node
        .sections()
        .map(|(heading, body)| {
            let title = heading.text_content();
            let content: Vec<String> = body.iter().map(|n| n.text_content()).collect();
            (title, content)
        })
        .collect();
    Ok(sections)
}

/// Flattens a Markdown document into human-readable plain text.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::markdown_text;
///
/// let text = markdown_text(b"# Title\n\nHello **world**")?;
/// assert!(text.contains("Title"));
/// assert!(text.contains("world"));
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn markdown_text(input: &[u8]) -> Result<String, ConvertError> {
    let node = crate::desktop::markdown::parse_md(input)
        .map_err(|e| ConvertError::parse(format!("{:?}", e.kind)))?;
    Ok(node.text_content())
}

/// Validates Markdown inline syntax without parsing a full block-level document.
///
/// # Examples
///
/// ```rust
/// use omnifile::api::validate_inline_markdown;
///
/// validate_inline_markdown("**bold** and `code`")?;
/// # Ok::<(), omnifile::api::ConvertError>(())
/// ```
pub fn validate_inline_markdown(input: &str) -> Result<(), ConvertError> {
    crate::desktop::markdown::validate_inline(input, 0)
        .map_err(|e| ConvertError::parse(format!("{:?}", e.kind)))
}

#[cfg(feature = "pdf")]
pub(crate) fn collect_image_references(node: &MdNode, refs: &mut Vec<String>) {
    match node {
        MdNode::Document { children }
        | MdNode::BlockQuote { children }
        | MdNode::List {
            items: children, ..
        } => children
            .iter()
            .for_each(|node| collect_image_references(node, refs)),
        MdNode::Paragraph { spans } | MdNode::ListItem { children: spans } => {
            refs.extend(spans.iter().filter_map(|span| match span {
                MdInline::Image { url, .. } => Some(url.clone()),
                _ => None,
            }));
        }
        _ => {}
    }
}

#[cfg(feature = "pdf")]
pub(crate) fn parse_rich_source(input: &[u8]) -> Result<MdNode, ConvertError> {
    super::parse_md(input).map_err(|error| {
        let p = error.line_column(input);
        ConvertError::parse(format!("{:?} at {}:{}", error.kind, p.line, p.column))
    })
}

use crate::core::omni::parser::Format;
use crate::core::omni::parser::utf8_error;
pub(crate) fn describe_omni(input: &[u8]) -> Result<Vec<String>, ConvertError> {
    let text = core::str::from_utf8(input).map_err(|e| utf8_error(Format::Markdown, input, e))?;
    validate_markdown_omni(text.as_bytes())?;
    Ok(vec!["markdown".to_owned()])
}
