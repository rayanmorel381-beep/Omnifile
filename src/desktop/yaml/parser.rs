//! YAML parser implementation, indentation checks, and scalar resolution flow.

use super::error::{YamlError, YamlErrorKind};
use super::lexer::{LineCursor, YamlLine};
use super::scalar::parse_scalar;
use super::value::YamlValue;
use std::collections::BTreeSet;

/// Default maximum nesting depth accepted by the YAML parser.
pub const DEFAULT_MAX_YAML_DEPTH: usize = 64;

/// Resource limits used to bound YAML parsing on large or untrusted input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct YamlLimits {
    /// Maximum nesting depth allowed for mappings and sequences.
    pub max_depth: usize,
    /// Maximum length allowed for a scalar value after trimming.
    pub max_scalar_len: usize,
    /// Maximum number of items allowed in a single sequence.
    pub max_sequence_len: usize,
    /// Maximum number of entries allowed in a single mapping.
    pub max_mapping_len: usize,
    /// Maximum total node count accepted during the parse.
    pub max_node_count: usize,
}

/// Conservative default limits for YAML parsing and validation.
pub const DEFAULT_YAML_LIMITS: YamlLimits = YamlLimits {
    max_depth: DEFAULT_MAX_YAML_DEPTH,
    max_scalar_len: 64 * 1024,
    max_sequence_len: 16 * 1024,
    max_mapping_len: 16 * 1024,
    max_node_count: 128 * 1024,
};

/// Stateful YAML parser configured through [`YamlLimits`].
pub struct YamlParser<'a> {
    cursor: LineCursor<'a>,
    limits: YamlLimits,
    nodes_seen: usize,
}

impl<'a> YamlParser<'a> {
    /// Creates a parser with [`DEFAULT_YAML_LIMITS`].
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self {
            cursor: LineCursor::new(bytes),
            limits: DEFAULT_YAML_LIMITS,
            nodes_seen: 0,
        }
    }

    /// Overrides only the maximum mapping / sequence nesting depth.
    pub const fn max_depth(mut self, max_depth: usize) -> Self {
        self.limits.max_depth = max_depth;
        self
    }

    /// Replaces the full parser limit set.
    pub const fn limits(mut self, limits: YamlLimits) -> Self {
        self.limits = limits;
        self
    }

    pub const fn with_limits(self, limits: YamlLimits) -> Self {
        self.limits(limits)
    }

    pub const fn with_max_depth(self, max_depth: usize) -> Self {
        self.max_depth(max_depth)
    }

    /// Parses the input into a format-specific [`YamlValue`] representation.
    pub fn parse(mut self) -> Result<YamlValue<'a>, YamlError> {
        let first = self
            .cursor
            .peek()?
            .ok_or(YamlError::new(YamlErrorKind::Eof, self.cursor.position()))?;
        self.parse_node(first.indent, 0)
    }

    /// Validates YAML structure without retaining the parsed representation.
    pub fn validate(mut self) -> Result<(), YamlError> {
        let first = self
            .cursor
            .peek()?
            .ok_or(YamlError::new(YamlErrorKind::Eof, self.cursor.position()))?;
        self.parse_node(first.indent, 0)?;
        if self.cursor.peek()?.is_some() {
            let line = self.cursor.peek()?.expect("peek checked is_some");
            return Err(YamlError::new(YamlErrorKind::UnexpectedToken, line.offset));
        }
        Ok(())
    }

    fn parse_node(&mut self, base_indent: usize, depth: usize) -> Result<YamlValue<'a>, YamlError> {
        if depth > self.limits.max_depth {
            return Err(YamlError::new(
                YamlErrorKind::MaxDepthExceeded,
                self.cursor.position(),
            ));
        }

        self.nodes_seen = self.nodes_seen.saturating_add(1);
        if self.nodes_seen > self.limits.max_node_count {
            return Err(YamlError::new(
                YamlErrorKind::MaxNodeCountExceeded,
                self.cursor.position(),
            ));
        }

        let line = self
            .cursor
            .peek()?
            .ok_or(YamlError::new(YamlErrorKind::Eof, self.cursor.position()))?;

        if line.indent < base_indent {
            return Err(YamlError::new(
                YamlErrorKind::InvalidIndentation,
                line.offset,
            ));
        }
        if line.indent > base_indent {
            return Err(YamlError::new(
                YamlErrorKind::InvalidIndentation,
                line.offset,
            ));
        }

        if is_sequence_entry(line.content) {
            self.parse_sequence(base_indent, depth + 1)
        } else if has_mapping_separator(line.content) {
            self.parse_mapping(base_indent, depth + 1)
        } else {
            self.parse_scalar_line(line)
        }
    }

    fn parse_scalar_line(&mut self, line: YamlLine<'a>) -> Result<YamlValue<'a>, YamlError> {
        let scalar = strip_inline_comment(line.content);
        if scalar.len() > self.limits.max_scalar_len {
            return Err(YamlError::new(
                YamlErrorKind::MaxScalarLengthExceeded,
                line.offset,
            ));
        }
        self.cursor.next()?;
        parse_scalar(scalar, line.offset)
    }

    fn parse_sequence(
        &mut self,
        base_indent: usize,
        depth: usize,
    ) -> Result<YamlValue<'a>, YamlError> {
        let mut count = 0usize;

        while let Some(line) = self.cursor.peek()? {
            if line.indent < base_indent {
                break;
            }
            if line.indent > base_indent {
                return Err(YamlError::new(
                    YamlErrorKind::InvalidIndentation,
                    line.offset,
                ));
            }
            if !is_sequence_entry(line.content) {
                break;
            }

            let item_text = strip_inline_comment(line.content[1..].trim_start());
            self.cursor.next()?;

            if split_mapping_entry(item_text).is_some() {
                let column = line.content[1..].len() - line.content[1..].trim_start().len() + 1;
                self.cursor.prepend_inline(YamlLine {
                    indent: base_indent + column,
                    content: item_text,
                    offset: line.offset + column,
                });
                self.parse_node(base_indent + column, depth)?;
            } else if !item_text.is_empty() {
                if item_text.len() > self.limits.max_scalar_len {
                    return Err(YamlError::new(
                        YamlErrorKind::MaxScalarLengthExceeded,
                        line.offset,
                    ));
                }
                parse_scalar(item_text, line.offset)?;
            } else {
                let nested = self
                    .cursor
                    .peek()?
                    .ok_or(YamlError::new(YamlErrorKind::Eof, line.offset))?;
                if nested.indent <= base_indent {
                    return Err(YamlError::new(
                        YamlErrorKind::InvalidIndentation,
                        nested.offset,
                    ));
                }
                self.parse_node(nested.indent, depth)?;
            }

            count = count.saturating_add(1);
            if count > self.limits.max_sequence_len {
                return Err(YamlError::new(
                    YamlErrorKind::MaxSequenceLengthExceeded,
                    line.offset,
                ));
            }
        }

        if count == 0 {
            return Err(YamlError::new(
                YamlErrorKind::UnexpectedToken,
                self.cursor.position(),
            ));
        }

        Ok(YamlValue::Sequence)
    }

    fn parse_mapping(
        &mut self,
        base_indent: usize,
        depth: usize,
    ) -> Result<YamlValue<'a>, YamlError> {
        let mut count = 0usize;

        while let Some(line) = self.cursor.peek()? {
            if line.indent < base_indent {
                break;
            }
            if line.indent > base_indent {
                return Err(YamlError::new(
                    YamlErrorKind::InvalidIndentation,
                    line.offset,
                ));
            }

            let Some((key, value_part)) = split_mapping_entry(line.content) else {
                break;
            };

            if key.is_empty() {
                return Err(YamlError::new(
                    YamlErrorKind::InvalidMappingKey,
                    line.offset,
                ));
            }
            if key.len() > self.limits.max_scalar_len {
                return Err(YamlError::new(
                    YamlErrorKind::MaxScalarLengthExceeded,
                    line.offset,
                ));
            }

            self.cursor.next()?;

            let value_part = strip_inline_comment(value_part);
            if !value_part.is_empty() {
                if value_part.len() > self.limits.max_scalar_len {
                    return Err(YamlError::new(
                        YamlErrorKind::MaxScalarLengthExceeded,
                        line.offset,
                    ));
                }
                parse_scalar(value_part, line.offset)?;
            } else {
                let next = self.cursor.peek()?;
                if let Some(next_line) = next
                    && next_line.indent > base_indent
                {
                    self.parse_node(next_line.indent, depth)?;
                }
            }

            count = count.saturating_add(1);
            if count > self.limits.max_mapping_len {
                return Err(YamlError::new(
                    YamlErrorKind::MaxMappingLengthExceeded,
                    line.offset,
                ));
            }
        }

        if count == 0 {
            return Err(YamlError::new(
                YamlErrorKind::UnexpectedToken,
                self.cursor.position(),
            ));
        }

        Ok(YamlValue::Mapping)
    }
}

fn is_sequence_entry(content: &str) -> bool {
    content.starts_with('-') && (content.len() == 1 || content.as_bytes()[1] == b' ')
}

fn has_mapping_separator(content: &str) -> bool {
    split_mapping_entry(content).is_some()
}

fn split_mapping_entry(content: &str) -> Option<(&str, &str)> {
    let bytes = content.as_bytes();
    let mut idx = 0usize;
    let mut in_single = false;
    let mut in_double = false;
    let mut flow_depth = 0usize;

    while idx < bytes.len() {
        match bytes[idx] {
            b'\'' if !in_double => {
                in_single = !in_single;
            }
            b'"' if !in_single && !is_escaped(bytes, idx) => {
                in_double = !in_double;
            }
            b'[' | b'{' if !in_single && !in_double => {
                flow_depth = flow_depth.saturating_add(1);
            }
            b']' | b'}' if !in_single && !in_double && flow_depth > 0 => {
                flow_depth -= 1;
            }
            b'#' if !in_single && !in_double && flow_depth == 0 => {
                break;
            }
            b':' if !in_single && !in_double && flow_depth == 0 => {
                let next = bytes.get(idx + 1).copied();
                if matches!(next, None | Some(b' ' | b'\t' | b'#')) {
                    let key = content[..idx].trim();
                    let value = content[idx + 1..].trim_start();
                    if key.is_empty() {
                        return None;
                    }
                    return Some((key, value));
                }
            }
            _ => {}
        }
        idx += 1;
    }

    None
}

pub(crate) fn strip_inline_comment(content: &str) -> &str {
    let bytes = content.as_bytes();
    let mut idx = 0usize;
    let mut in_single = false;
    let mut in_double = false;
    let mut flow_depth = 0usize;

    while idx < bytes.len() {
        match bytes[idx] {
            b'\'' if !in_double => {
                in_single = !in_single;
            }
            b'"' if !in_single && !is_escaped(bytes, idx) => {
                in_double = !in_double;
            }
            b'[' | b'{' if !in_single && !in_double => {
                flow_depth = flow_depth.saturating_add(1);
            }
            b']' | b'}' if !in_single && !in_double && flow_depth > 0 => {
                flow_depth -= 1;
            }
            b'#' if !in_single
                && !in_double
                && flow_depth == 0
                && (idx == 0 || bytes[idx - 1].is_ascii_whitespace()) =>
            {
                return content[..idx].trim_end();
            }
            _ => {}
        }
        idx += 1;
    }

    content.trim_end()
}

fn is_escaped(bytes: &[u8], idx: usize) -> bool {
    let mut slash_count = 0usize;
    let mut pos = idx;
    while pos > 0 {
        pos -= 1;
        if bytes[pos] == b'\\' {
            slash_count += 1;
        } else {
            break;
        }
    }
    slash_count % 2 == 1
}

/// Parses YAML input using [`DEFAULT_YAML_LIMITS`].
pub fn parse_yaml(bytes: &[u8]) -> Result<YamlValue<'_>, YamlError> {
    YamlParser::new(bytes).parse()
}

pub fn parse_yaml_with_limits(
    bytes: &[u8],
    limits: YamlLimits,
) -> Result<YamlValue<'_>, YamlError> {
    YamlParser::new(bytes).with_limits(limits).parse()
}

pub fn parse_yaml_with_max_depth(
    bytes: &[u8],
    max_depth: usize,
) -> Result<YamlValue<'_>, YamlError> {
    YamlParser::new(bytes).with_max_depth(max_depth).parse()
}

/// Performs fast YAML validation without keeping the parsed representation.
pub fn validate_yaml(bytes: &[u8]) -> Result<(), YamlError> {
    YamlParser::new(bytes).validate()
}

/// Reads and validates a YAML file from disk.
pub fn validate_yaml_file(path: &std::path::Path) -> Result<(), YamlError> {
    let bytes = std::fs::read(path).map_err(|_| YamlError::new(YamlErrorKind::IoError, 0))?;
    validate_yaml(&bytes)
}

/// Performs stricter YAML validation, including duplicate-key and indentation checks.
pub fn strict_validate_yaml(bytes: &[u8]) -> Result<(), YamlError> {
    YamlParser::new(bytes).validate()?;
    let text = core::str::from_utf8(bytes)
        .map_err(|_| YamlError::new(YamlErrorKind::UnexpectedToken, 0))?;
    ensure_no_tab_indentation(text)?;
    ensure_unique_mapping_keys(text)
}

fn ensure_no_tab_indentation(text: &str) -> Result<(), YamlError> {
    let mut offset = 0usize;
    for raw_line in text.lines() {
        let leading = raw_line
            .bytes()
            .take_while(|byte| matches!(*byte, b' ' | b'\t'))
            .collect::<Vec<_>>();
        if leading.contains(&b'\t') {
            return Err(YamlError::new(YamlErrorKind::InvalidIndentation, offset));
        }
        offset = offset.saturating_add(raw_line.len() + 1);
    }
    Ok(())
}

fn ensure_unique_mapping_keys(text: &str) -> Result<(), YamlError> {
    let mut scopes: Vec<(usize, BTreeSet<String>)> = Vec::new();
    let mut offset = 0usize;

    for raw_line in text.lines() {
        let trimmed_end = raw_line.trim_end();
        let indent = raw_line.bytes().take_while(|&b| b == b' ').count();
        let trimmed = trimmed_end.trim_start();

        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed == "---" || trimmed == "..." {
            offset = offset.saturating_add(raw_line.len() + 1);
            continue;
        }

        while matches!(scopes.last(), Some((scope_indent, _)) if indent < *scope_indent) {
            scopes.pop();
        }

        if is_sequence_entry(trimmed) {
            offset = offset.saturating_add(raw_line.len() + 1);
            continue;
        }

        if let Some((key, _)) = split_mapping_entry(trimmed) {
            if !matches!(scopes.last(), Some((scope_indent, _)) if *scope_indent == indent) {
                scopes.push((indent, BTreeSet::new()));
            }

            let normalized = key.trim().to_owned();
            let (_, keys) = scopes.last_mut().expect("scope just pushed or reused");
            if !keys.insert(normalized) {
                return Err(YamlError::new(
                    YamlErrorKind::InvalidMappingKey,
                    offset.saturating_add(indent),
                ));
            }
        }

        offset = offset.saturating_add(raw_line.len() + 1);
    }

    Ok(())
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::parser::Format;
use crate::core::omni::parser::utf8_error;
use crate::core::omni::value::OmniValue;

pub(crate) fn parse_yaml_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    crate::desktop::yaml::parser::YamlParser::new(input)
        .limits(crate::desktop::yaml::parser::DEFAULT_YAML_LIMITS)
        .parse()
        .map_err(|error| {
            let pos = error.line_column(input);
            ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
        })?;
    let lines = collect_yaml_lines(input)?;
    if lines.is_empty() {
        return Err(ConvertError::parse("empty yaml"));
    }
    let mut pos = 0usize;
    let base_indent = lines[0].0;
    parse_yaml_node(&lines, &mut pos, base_indent)
}

pub(crate) fn validate_yaml_omni(input: &[u8]) -> Result<(), ConvertError> {
    crate::desktop::yaml::validate_yaml(input).map_err(|error| {
        let pos = error.line_column(input);
        ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
    })
}

fn collect_yaml_lines(input: &[u8]) -> Result<Vec<(usize, &str)>, ConvertError> {
    let text =
        core::str::from_utf8(input).map_err(|error| utf8_error(Format::Yaml, input, error))?;
    let mut lines = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_end();
        let indent = trimmed.len() - trimmed.trim_start_matches(' ').len();
        let content = trimmed.trim_start();
        if content.is_empty() || content.starts_with('#') || content == "---" || content == "..." {
            continue;
        }
        let content = crate::desktop::yaml::parser::strip_inline_comment(content);
        if let Some(tail) = content.strip_prefix("- ") {
            let item = tail.trim_start();
            if find_yaml_colon(item).is_some() {
                lines.push((indent, "-"));
                lines.push((indent + content.len() - item.len(), item));
                continue;
            }
        }
        lines.push((indent, content));
    }
    Ok(lines)
}

fn parse_yaml_node(
    lines: &[(usize, &str)],
    pos: &mut usize,
    base_indent: usize,
) -> Result<OmniValue, ConvertError> {
    if *pos >= lines.len() {
        return Ok(OmniValue::Null);
    }
    let content = lines[*pos].1;
    if content.starts_with("- ") || content == "-" {
        parse_yaml_sequence(lines, pos, base_indent)
    } else if find_yaml_colon(content).is_some() {
        parse_yaml_mapping(lines, pos, base_indent)
    } else {
        let value = yaml_scalar_to_omni(content.trim());
        *pos += 1;
        Ok(value)
    }
}

fn parse_yaml_mapping(
    lines: &[(usize, &str)],
    pos: &mut usize,
    base_indent: usize,
) -> Result<OmniValue, ConvertError> {
    let mut map = Vec::new();
    while *pos < lines.len() {
        let (indent, content) = lines[*pos];
        if indent < base_indent {
            break;
        }
        if indent > base_indent {
            return Err(ConvertError::parse("unexpected indentation in mapping"));
        }
        if content.starts_with("- ") || content == "-" {
            break;
        }
        match find_yaml_colon(content) {
            None => break,
            Some(colon_idx) => {
                let raw_key = content[..colon_idx].trim();
                let key = yaml_quoted(raw_key).unwrap_or_else(|| raw_key.to_owned());
                let value_str = content[colon_idx + 1..].trim();
                *pos += 1;
                let value = if value_str.is_empty() {
                    if *pos < lines.len() && lines[*pos].0 > base_indent {
                        let nested_indent = lines[*pos].0;
                        parse_yaml_node(lines, pos, nested_indent)?
                    } else {
                        OmniValue::Null
                    }
                } else {
                    yaml_scalar_to_omni(value_str)
                };
                map.push((key, value));
            }
        }
    }
    Ok(OmniValue::Map(map))
}

fn parse_yaml_sequence(
    lines: &[(usize, &str)],
    pos: &mut usize,
    base_indent: usize,
) -> Result<OmniValue, ConvertError> {
    let mut items = Vec::new();
    while *pos < lines.len() {
        let (indent, content) = lines[*pos];
        if indent != base_indent {
            break;
        }
        let item_content = if content == "-" {
            ""
        } else if let Some(rest) = content.strip_prefix("- ") {
            rest
        } else {
            break;
        };
        *pos += 1;
        let item = if item_content.is_empty() {
            if *pos < lines.len() && lines[*pos].0 > base_indent {
                let nested_indent = lines[*pos].0;
                parse_yaml_node(lines, pos, nested_indent)?
            } else {
                OmniValue::Null
            }
        } else {
            yaml_scalar_to_omni(item_content)
        };
        items.push(item);
    }
    Ok(OmniValue::Array(items))
}

fn find_yaml_colon(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut in_single = false;
    let mut in_double = false;
    let mut idx = 0usize;
    while idx < bytes.len() {
        match bytes[idx] {
            b'\'' if !in_double => {
                in_single = !in_single;
                idx += 1;
            }
            b'"' if !in_single => {
                in_double = !in_double;
                idx += 1;
            }
            b':' if !in_single && !in_double => {
                if idx + 1 >= bytes.len() || matches!(bytes[idx + 1], b' ' | b'\t') {
                    return Some(idx);
                }
                idx += 1;
            }
            _ => idx += 1,
        }
    }
    None
}

fn yaml_scalar_to_omni(text: &str) -> OmniValue {
    let trimmed = text.trim();
    if trimmed == "[]" {
        return OmniValue::Array(Vec::new());
    }
    if trimmed == "{}" {
        return OmniValue::Map(Vec::new());
    }
    if trimmed.is_empty() || matches!(trimmed, "null" | "Null" | "NULL" | "~") {
        return OmniValue::Null;
    }
    if matches!(trimmed, "true" | "True" | "TRUE") {
        return OmniValue::Bool(true);
    }
    if matches!(trimmed, "false" | "False" | "FALSE") {
        return OmniValue::Bool(false);
    }
    if let Some(text) = yaml_quoted(trimmed) {
        return OmniValue::String(text);
    }
    if let Ok(value) = trimmed.parse::<i64>() {
        return OmniValue::Integer(value);
    }
    if let Ok(value) = trimmed.parse::<f64>() {
        return OmniValue::Float(value);
    }
    OmniValue::String(trimmed.to_owned())
}

fn yaml_quoted(text: &str) -> Option<String> {
    if text.len() < 2 {
        return None;
    }
    match (text.as_bytes().first(), text.as_bytes().last()) {
        (Some(b'\''), Some(b'\'')) => Some(text[1..text.len() - 1].replace("''", "'")),
        (Some(b'"'), Some(b'"')) => {
            match crate::desktop::json::parser::parse_json_omni(text.as_bytes()) {
                Ok(OmniValue::String(decoded)) => Some(decoded),
                _ => Some(text[1..text.len() - 1].to_owned()),
            }
        }
        _ => None,
    }
}

use crate::core::omni::parser::parse_error_with_context;
pub(crate) fn describe_omni(input: &[u8]) -> Result<Vec<String>, ConvertError> {
    let val = crate::desktop::yaml::parse_yaml(input).map_err(|e| {
        parse_error_with_context(Format::Yaml, input, e.offset, format!("{:?}", e.kind))
    })?;
    let mut tags = Vec::new();
    if val.is_mapping() {
        tags.push("mapping".to_owned());
    }
    if val.is_sequence() {
        tags.push("sequence".to_owned());
    }
    if let Some(s) = val.as_str() {
        tags.push(s.to_owned());
    }
    if let Some(b) = val.as_bool() {
        tags.push(b.to_string());
    }
    if let Some(n) = val.as_number() {
        tags.push(n.to_string());
    }
    Ok(tags)
}
