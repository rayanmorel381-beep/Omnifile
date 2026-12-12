//! TOML parser implementation, nesting checks, and strict validation rules.

use super::error::{TomlError, TomlErrorKind};
use super::lexer::Cursor;
use super::value::TomlValue;

/// Resource limits used to bound TOML parsing on large or adversarial input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TomlLimits {
    /// Maximum allowed nesting depth across tables, arrays, and inline tables.
    pub max_depth: usize,
    /// Maximum allowed length for a parsed key.
    pub max_key_len: usize,
    /// Maximum allowed length for a parsed string literal.
    pub max_string_len: usize,
    /// Maximum number of elements accepted in a single array.
    pub max_array_len: usize,
    /// Maximum number of entries accepted in a single table.
    pub max_table_len: usize,
    /// Maximum total node count accepted during the parse.
    pub max_node_count: usize,
}

/// Conservative default limits for TOML parsing and validation.
pub const DEFAULT_TOML_LIMITS: TomlLimits = TomlLimits {
    max_depth: 64,
    max_key_len: 256,
    max_string_len: 64 * 1024,
    max_array_len: 16 * 1024,
    max_table_len: 16 * 1024,
    max_node_count: 128 * 1024,
};

/// Stateful TOML parser configured through [`TomlLimits`].
pub struct TomlParser<'a> {
    cursor: Cursor<'a>,
    limits: TomlLimits,
    nodes_seen: usize,
}

impl<'a> TomlParser<'a> {
    /// Creates a parser with [`DEFAULT_TOML_LIMITS`].
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self {
            cursor: Cursor::new(bytes),
            limits: DEFAULT_TOML_LIMITS,
            nodes_seen: 0,
        }
    }

    /// Replaces the full parser limit set.
    pub const fn limits(mut self, limits: TomlLimits) -> Self {
        self.limits = limits;
        self
    }

    pub const fn with_limits(self, limits: TomlLimits) -> Self {
        self.limits(limits)
    }

    pub const fn with_max_depth(self, max_depth: usize) -> Self {
        self.limits(TomlLimits {
            max_depth,
            ..DEFAULT_TOML_LIMITS
        })
    }

    /// Parses the input into a format-specific [`TomlValue`] tree.
    pub fn parse(mut self) -> Result<TomlValue<'a>, TomlError> {
        self.parse_document()?;
        Ok(TomlValue::Table)
    }

    /// Validates TOML structure without retaining the parsed tree.
    pub fn validate(mut self) -> Result<(), TomlError> {
        self.parse_document()
    }

    fn tick_node(&mut self) -> Result<(), TomlError> {
        self.nodes_seen = self.nodes_seen.saturating_add(1);
        if self.nodes_seen > self.limits.max_node_count {
            return Err(TomlError::new(
                TomlErrorKind::MaxNodeCountExceeded,
                self.cursor.position(),
            ));
        }
        Ok(())
    }

    fn parse_document(&mut self) -> Result<(), TomlError> {
        let mut table_depth = 0;
        loop {
            self.cursor.skip_whitespace_and_newlines();
            self.cursor.skip_comment_and_newline();
            if self.cursor.is_eof() {
                break;
            }
            match self.cursor.peek() {
                Some(b'[') => table_depth = self.parse_table_header()?,
                Some(b'#') => {
                    self.cursor.skip_comment_and_newline();
                }
                Some(b'\n' | b'\r') => {
                    self.cursor.advance(1);
                }
                None => break,
                _ => self.parse_keyval(table_depth)?,
            }
        }
        Ok(())
    }

    fn parse_table_header(&mut self) -> Result<usize, TomlError> {
        self.tick_node()?;
        self.cursor.advance(1);
        let array_table = self.cursor.try_consume(b'[');
        self.cursor.skip_whitespace_inline();
        let depth = self.parse_key(0)?;
        self.cursor.skip_whitespace_inline();
        self.cursor.expect(b']')?;
        if array_table {
            self.cursor.expect(b']')?;
        }
        self.cursor.skip_comment_and_newline();
        Ok(depth)
    }

    fn parse_keyval(&mut self, depth: usize) -> Result<(), TomlError> {
        self.cursor.skip_whitespace_inline();
        let depth = self.parse_key(depth)?;
        self.cursor.skip_whitespace_inline();
        self.cursor.expect(b'=')?;
        self.cursor.skip_whitespace_inline();
        self.parse_value(depth)?;
        self.cursor.skip_comment_and_newline();
        Ok(())
    }

    fn parse_key(&mut self, parent_depth: usize) -> Result<usize, TomlError> {
        let key = self.cursor.read_key()?;
        if key.len() > self.limits.max_key_len {
            return Err(TomlError::new(
                TomlErrorKind::MaxKeyLengthExceeded,
                self.cursor.position(),
            ));
        }

        let mut depth = parent_depth.saturating_add(1);
        self.cursor.skip_whitespace_inline();
        while self.cursor.try_consume(b'.') {
            depth = depth.saturating_add(1);
            if depth > self.limits.max_depth {
                return Err(TomlError::new(
                    TomlErrorKind::MaxDepthExceeded,
                    self.cursor.position(),
                ));
            }
            self.cursor.skip_whitespace_inline();
            let dotted = self.cursor.read_key()?;
            if dotted.len() > self.limits.max_key_len {
                return Err(TomlError::new(
                    TomlErrorKind::MaxKeyLengthExceeded,
                    self.cursor.position(),
                ));
            }
            self.cursor.skip_whitespace_inline();
        }
        if depth > self.limits.max_depth {
            return Err(TomlError::new(
                TomlErrorKind::MaxDepthExceeded,
                self.cursor.position(),
            ));
        }
        Ok(depth)
    }

    fn parse_value(&mut self, depth: usize) -> Result<TomlValue<'a>, TomlError> {
        if depth > self.limits.max_depth {
            return Err(TomlError::new(
                TomlErrorKind::MaxDepthExceeded,
                self.cursor.position(),
            ));
        }
        self.tick_node()?;
        match self.cursor.peek() {
            Some(b'"' | b'\'') => {
                let s = self.cursor.read_string()?;
                if s.len() > self.limits.max_string_len {
                    return Err(TomlError::new(
                        TomlErrorKind::MaxStringLengthExceeded,
                        self.cursor.position(),
                    ));
                }
                Ok(TomlValue::String(s))
            }
            Some(b't') => {
                self.expect_keyword(b"true")?;
                Ok(TomlValue::Bool(true))
            }
            Some(b'f') => {
                self.expect_keyword(b"false")?;
                Ok(TomlValue::Bool(false))
            }
            Some(b'[') => self.parse_array(depth + 1),
            Some(b'{') => self.parse_inline_table(depth),
            Some(b) if b.is_ascii_digit() || b == b'-' || b == b'+' => self.parse_number_or_date(),
            _ => Err(TomlError::new(
                TomlErrorKind::UnexpectedToken,
                self.cursor.position(),
            )),
        }
    }

    fn expect_keyword(&mut self, kw: &[u8]) -> Result<(), TomlError> {
        let start = self.cursor.position();
        let len = kw.len();
        for &b in kw {
            match self.cursor.peek() {
                Some(got) if got == b => {
                    self.cursor.advance(1);
                }
                Some(_) => return Err(TomlError::new(TomlErrorKind::UnexpectedToken, start)),
                None => return Err(TomlError::new(TomlErrorKind::Eof, start + len)),
            }
        }
        Ok(())
    }

    fn parse_number_or_date(&mut self) -> Result<TomlValue<'a>, TomlError> {
        let pos = self.cursor.position();
        let raw = self.cursor.read_number_or_date_raw();
        if raw.is_empty() {
            return Err(TomlError::new(TomlErrorKind::InvalidNumber, pos));
        }
        let clean: String = raw.chars().filter(|&c| c != '_').collect();
        if let Ok(i) = clean.parse::<i64>() {
            return Ok(TomlValue::Integer(i));
        }
        if let Ok(f) = clean.parse::<f64>() {
            return Ok(TomlValue::Float(f));
        }
        Ok(TomlValue::String(raw))
    }

    fn parse_array(&mut self, depth: usize) -> Result<TomlValue<'a>, TomlError> {
        self.cursor.advance(1);
        let mut count = 0usize;
        loop {
            self.cursor.skip_whitespace_and_newlines();
            self.skip_comments_and_whitespace();
            if self.cursor.try_consume(b']') {
                return Ok(TomlValue::Array);
            }
            self.parse_value(depth)?;
            count = count.saturating_add(1);
            if count > self.limits.max_array_len {
                return Err(TomlError::new(
                    TomlErrorKind::MaxArrayLengthExceeded,
                    self.cursor.position(),
                ));
            }
            self.cursor.skip_whitespace_and_newlines();
            self.skip_comments_and_whitespace();
            if !self.cursor.try_consume(b',') {
                self.cursor.skip_whitespace_and_newlines();
                self.skip_comments_and_whitespace();
                if self.cursor.try_consume(b']') {
                    return Ok(TomlValue::Array);
                }
                return Err(TomlError::new(
                    TomlErrorKind::UnterminatedArray,
                    self.cursor.position(),
                ));
            }
        }
    }

    fn parse_inline_table(&mut self, depth: usize) -> Result<TomlValue<'a>, TomlError> {
        self.cursor.advance(1);
        self.cursor.skip_whitespace_inline();
        let mut count = 0usize;
        if self.cursor.try_consume(b'}') {
            return Ok(TomlValue::InlineTable);
        }
        loop {
            let depth = self.parse_key(depth)?;
            self.cursor.skip_whitespace_inline();
            self.cursor.expect(b'=')?;
            self.cursor.skip_whitespace_inline();
            self.parse_value(depth)?;
            count = count.saturating_add(1);
            if count > self.limits.max_table_len {
                return Err(TomlError::new(
                    TomlErrorKind::MaxTableLengthExceeded,
                    self.cursor.position(),
                ));
            }
            self.cursor.skip_whitespace_inline();
            if self.cursor.try_consume(b'}') {
                return Ok(TomlValue::InlineTable);
            }
            self.cursor.expect(b',')?;
            self.cursor.skip_whitespace_inline();
        }
    }

    fn skip_comments_and_whitespace(&mut self) {
        loop {
            self.cursor.skip_whitespace_and_newlines();
            if self.cursor.peek() == Some(b'#') {
                while !matches!(self.cursor.peek(), Some(b'\n') | None) {
                    self.cursor.next_byte();
                }
            } else {
                break;
            }
        }
    }
}

/// Parses TOML input using [`DEFAULT_TOML_LIMITS`].
pub fn parse_toml(bytes: &[u8]) -> Result<TomlValue<'_>, TomlError> {
    TomlParser::new(bytes).parse()
}

pub fn parse_toml_with_limits(
    bytes: &[u8],
    limits: TomlLimits,
) -> Result<TomlValue<'_>, TomlError> {
    TomlParser::new(bytes).with_limits(limits).parse()
}

pub fn parse_toml_with_max_depth(
    bytes: &[u8],
    max_depth: usize,
) -> Result<TomlValue<'_>, TomlError> {
    TomlParser::new(bytes).with_max_depth(max_depth).parse()
}

/// Performs fast TOML validation without keeping the parsed tree.
pub fn validate_toml(bytes: &[u8]) -> Result<(), TomlError> {
    TomlParser::new(bytes).validate()
}

/// Reads and validates a TOML file from disk.
pub fn validate_toml_file(path: &std::path::Path) -> Result<(), TomlError> {
    let bytes = std::fs::read(path).map_err(|_| TomlError::new(TomlErrorKind::IoError, 0))?;
    validate_toml(&bytes)
}

/// Performs stricter TOML validation, including duplicate-key and date checks.
pub fn strict_validate_toml(bytes: &[u8]) -> Result<(), TomlError> {
    TomlParser::new(bytes).validate()?;
    let text =
        core::str::from_utf8(bytes).map_err(|_| TomlError::new(TomlErrorKind::InvalidUtf8, 0))?;
    let mut tables: Vec<String> = Vec::new();
    let mut current_keys: Vec<String> = Vec::new();
    for (offset, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with("[[") && trimmed.ends_with("]]") {
            current_keys.clear();
        } else if trimmed.starts_with('[') && trimmed.ends_with(']') && !trimmed.starts_with("[[") {
            let name = trimmed[1..trimmed.len() - 1].trim().to_owned();
            if tables.contains(&name) {
                return Err(TomlError::new(TomlErrorKind::DuplicateTable, offset));
            }
            tables.push(name);
            current_keys.clear();
        } else if let Some(eq) = trimmed.find('=') {
            let key = trimmed[..eq].trim().to_owned();
            if current_keys.contains(&key) {
                return Err(TomlError::new(TomlErrorKind::DuplicateKey, offset));
            }
            current_keys.push(key);
            let val = trimmed[eq + 1..].trim();
            if val.starts_with('{') && !val.ends_with('}') {
                return Err(TomlError::new(
                    TomlErrorKind::UnterminatedInlineTable,
                    offset,
                ));
            }
            if looks_like_toml_date(val) && !is_valid_toml_date(val) {
                return Err(TomlError::new(TomlErrorKind::InvalidDate, offset));
            }
        }
    }
    Ok(())
}

fn looks_like_toml_date(s: &str) -> bool {
    s.len() >= 10
        && s.as_bytes()[4] == b'-'
        && s.as_bytes()[7] == b'-'
        && s[..4].bytes().all(|b| b.is_ascii_digit())
}

fn is_valid_toml_date(s: &str) -> bool {
    let date_part = s.split(['T', 't', ' ']).next().unwrap_or("");
    let parts: Vec<&str> = date_part.split('-').collect();
    if parts.len() != 3 {
        return false;
    }
    let month = parts[1].parse::<u32>().unwrap_or(0);
    let day = parts[2].parse::<u32>().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

/// Classifies a numeric TOML token without constructing a document.
pub(crate) fn parse_toml_number(text: &str) -> Option<TomlValue<'_>> {
    if text == "inf" || text == "+inf" {
        return Some(TomlValue::Float(f64::INFINITY));
    }
    if text == "-inf" {
        return Some(TomlValue::Float(f64::NEG_INFINITY));
    }
    if text == "nan" || text == "+nan" || text == "-nan" {
        return Some(TomlValue::Float(f64::NAN));
    }
    if let Ok(value) = text.parse::<i64>() {
        return Some(TomlValue::Integer(value));
    }
    if let Some(hex) = text.strip_prefix("0x")
        && let Ok(value) = i64::from_str_radix(hex, 16)
    {
        return Some(TomlValue::Integer(value));
    }
    if let Some(oct) = text.strip_prefix("0o")
        && let Ok(value) = i64::from_str_radix(oct, 8)
    {
        return Some(TomlValue::Integer(value));
    }
    if let Some(bin) = text.strip_prefix("0b")
        && let Ok(value) = i64::from_str_radix(bin, 2)
    {
        return Some(TomlValue::Integer(value));
    }
    if let Ok(value) = text.parse::<f64>() {
        return Some(TomlValue::Float(value));
    }
    None
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::parser::Format;
use crate::core::omni::parser::utf8_error;
use crate::core::omni::value::OmniValue;

struct TomlSection {
    name: String,
    is_aot: bool,
    entries: Vec<(String, OmniValue)>,
}

pub(crate) fn parse_toml_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    crate::desktop::toml::parser::TomlParser::new(input)
        .limits(crate::desktop::toml::parser::DEFAULT_TOML_LIMITS)
        .parse()
        .map_err(|error| {
            let pos = error.line_column(input);
            ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
        })?;
    let text =
        core::str::from_utf8(input).map_err(|error| utf8_error(Format::Toml, input, error))?;
    let mut sections = vec![TomlSection {
        name: String::new(),
        is_aot: false,
        entries: Vec::new(),
    }];

    for raw_line in text.lines() {
        let line = strip_toml_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("[[") && line.ends_with("]]") && line.len() > 4 {
            sections.push(TomlSection {
                name: line[2..line.len() - 2].trim().to_owned(),
                is_aot: true,
                entries: Vec::new(),
            });
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') && !line.starts_with("[[") {
            sections.push(TomlSection {
                name: line[1..line.len() - 1].trim().to_owned(),
                is_aot: false,
                entries: Vec::new(),
            });
            continue;
        }
        if let Some(eq_pos) = find_toml_eq_pos(line) {
            let key = line[..eq_pos].trim().to_owned();
            let value = parse_toml_value(line[eq_pos + 1..].trim())?;
            if let Some(section) = sections.last_mut() {
                section.entries.push((key, value));
            }
        }
    }

    Ok(build_toml_tree(sections))
}

pub(crate) fn validate_toml_omni(input: &[u8]) -> Result<(), ConvertError> {
    crate::desktop::toml::validate_toml(input).map_err(|error| {
        let pos = error.line_column(input);
        ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
    })
}

fn build_toml_tree(sections: Vec<TomlSection>) -> OmniValue {
    let mut root = Vec::new();
    for section in sections {
        if section.name.is_empty() {
            for (key, value) in section.entries {
                root.push((key, value));
            }
            continue;
        }
        if section.is_aot {
            let keys: Vec<&str> = section.name.split('.').collect();
            append_to_toml_aot(&mut root, &keys, OmniValue::Map(section.entries));
        } else {
            let keys: Vec<&str> = section.name.split('.').collect();
            set_toml_nested(&mut root, &keys, OmniValue::Map(section.entries));
        }
    }
    OmniValue::Map(root)
}

fn set_toml_nested(map: &mut Vec<(String, OmniValue)>, keys: &[&str], value: OmniValue) {
    if keys.is_empty() {
        return;
    }
    if keys.len() == 1 {
        if let Some(index) = map.iter().position(|(key, _)| key.as_str() == keys[0]) {
            map[index].1 = value;
        } else {
            map.push((keys[0].to_owned(), value));
        }
        return;
    }

    let key = keys[0];
    let rest = &keys[1..];
    match map.iter().position(|(name, _)| name.as_str() == key) {
        Some(index) => {
            if let OmniValue::Map(children) = &mut map[index].1 {
                set_toml_nested(children, rest, value);
            } else {
                let mut children = Vec::new();
                set_toml_nested(&mut children, rest, value);
                map[index].1 = OmniValue::Map(children);
            }
        }
        None => {
            let mut children = Vec::new();
            set_toml_nested(&mut children, rest, value);
            map.push((key.to_owned(), OmniValue::Map(children)));
        }
    }
}

fn append_to_toml_aot(map: &mut Vec<(String, OmniValue)>, keys: &[&str], item: OmniValue) {
    if keys.is_empty() {
        return;
    }
    if keys.len() == 1 {
        if let Some(index) = map.iter().position(|(key, _)| key.as_str() == keys[0]) {
            if let OmniValue::Array(items) = &mut map[index].1 {
                items.push(item);
            } else {
                map[index].1 = OmniValue::Array(vec![item]);
            }
        } else {
            map.push((keys[0].to_owned(), OmniValue::Array(vec![item])));
        }
        return;
    }

    let key = keys[0];
    let rest = &keys[1..];
    match map.iter().position(|(name, _)| name.as_str() == key) {
        Some(index) => {
            if let OmniValue::Map(children) = &mut map[index].1 {
                append_to_toml_aot(children, rest, item);
            }
        }
        None => {
            let mut children = Vec::new();
            append_to_toml_aot(&mut children, rest, item);
            map.push((key.to_owned(), OmniValue::Map(children)));
        }
    }
}

fn find_toml_eq_pos(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut in_single = false;
    let mut in_double = false;
    for (index, &byte) in bytes.iter().enumerate() {
        match byte {
            b'\'' if !in_double => in_single = !in_single,
            b'"' if !in_single => in_double = !in_double,
            b'=' if !in_single && !in_double => return Some(index),
            _ => {}
        }
    }
    None
}

fn strip_toml_comment(text: &str) -> &str {
    let bytes = text.as_bytes();
    let mut in_single = false;
    let mut in_double = false;
    for (index, &byte) in bytes.iter().enumerate() {
        match byte {
            b'\'' if !in_double => in_single = !in_single,
            b'"' if !in_single => in_double = !in_double,
            b'#' if !in_single && !in_double => return &text[..index],
            _ => {}
        }
    }
    text
}

fn parse_toml_value(text: &str) -> Result<OmniValue, ConvertError> {
    let mut parser = TomlValueParser { s: text, pos: 0 };
    parser.parse()
}

struct TomlValueParser<'a> {
    s: &'a str,
    pos: usize,
}

impl<'a> TomlValueParser<'a> {
    fn peek(&self) -> Option<char> {
        self.s[self.pos..].chars().next()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.pos += 1;
        }
    }

    fn skip_ws_and_nl(&mut self) {
        loop {
            while matches!(self.peek(), Some(' ' | '\t' | '\n' | '\r')) {
                self.pos += 1;
            }
            if self.peek() != Some('#') {
                break;
            }
            self.pos += self.s[self.pos..]
                .find('\n')
                .unwrap_or(self.s.len() - self.pos);
        }
    }

    fn parse(&mut self) -> Result<OmniValue, ConvertError> {
        self.skip_ws();
        match self.peek() {
            Some('"') => self.parse_basic_string(),
            Some('\'') => self.parse_literal_string(),
            Some('[') => self.parse_array(),
            Some('{') => self.parse_inline_table(),
            _ => self.parse_scalar(),
        }
    }

    fn parse_basic_string(&mut self) -> Result<OmniValue, ConvertError> {
        self.pos += 1;
        let multiline = self.s[self.pos..].starts_with("\"\"");
        if multiline {
            self.pos += 2;
        }
        let mut out = String::new();
        while self.pos < self.s.len() {
            if multiline && self.s[self.pos..].starts_with("\"\"") {
                self.pos += 3;
                return Ok(OmniValue::String(out));
            }
            let ch = self.s[self.pos..].chars().next().unwrap_or('\0');
            if !multiline && ch == '"' {
                self.pos += ch.len_utf8();
                return Ok(OmniValue::String(out));
            }
            if ch == '\\' {
                self.pos += 1;
                let escaped = self.s[self.pos..]
                    .chars()
                    .next()
                    .ok_or_else(|| ConvertError::parse("truncated escape"))?;
                self.pos += escaped.len_utf8();
                match escaped {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'b' => out.push('\x08'),
                    'f' => out.push('\x0C'),
                    _ => {
                        out.push('\\');
                        out.push(escaped);
                    }
                }
            } else {
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        Err(ConvertError::parse("unterminated string"))
    }

    fn parse_literal_string(&mut self) -> Result<OmniValue, ConvertError> {
        self.pos += 1;
        let multiline = self.s[self.pos..].starts_with("''");
        if multiline {
            self.pos += 2;
        }
        let start = self.pos;
        loop {
            if self.pos >= self.s.len() {
                return Err(ConvertError::parse("unterminated literal string"));
            }
            if multiline && self.s[self.pos..].starts_with("'''") {
                let content = self.s[start..self.pos].to_owned();
                self.pos += 3;
                return Ok(OmniValue::String(content));
            }
            let ch = self.s[self.pos..].chars().next().unwrap_or('\0');
            if !multiline && ch == '\'' {
                let content = self.s[start..self.pos].to_owned();
                self.pos += 1;
                return Ok(OmniValue::String(content));
            }
            self.pos += ch.len_utf8();
        }
    }

    fn parse_array(&mut self) -> Result<OmniValue, ConvertError> {
        self.pos += 1;
        let mut items = Vec::new();
        loop {
            self.skip_ws_and_nl();
            if self.peek() == Some(']') {
                self.pos += 1;
                break;
            }
            if self.peek().is_none() {
                return Err(ConvertError::parse("unterminated TOML array"));
            }
            items.push(self.parse()?);
            self.skip_ws_and_nl();
            match self.peek() {
                Some(']') => {
                    self.pos += 1;
                    break;
                }
                Some(',') => {
                    self.pos += 1;
                }
                _ => {
                    return Err(ConvertError::parse(
                        "expected comma or closing bracket in TOML array",
                    ));
                }
            }
        }
        Ok(OmniValue::Array(items))
    }

    fn parse_inline_table(&mut self) -> Result<OmniValue, ConvertError> {
        self.pos += 1;
        let mut map = Vec::new();
        loop {
            self.skip_ws();
            if self.peek() == Some('}') {
                self.pos += 1;
                break;
            }
            if self.peek().is_none() {
                break;
            }
            let key = self.read_key();
            self.skip_ws();
            if self.peek() != Some('=') {
                break;
            }
            self.pos += 1;
            let value = self.parse()?;
            map.push((key, value));
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.pos += 1;
                }
                Some('}') => {
                    self.pos += 1;
                    break;
                }
                _ => break,
            }
        }
        Ok(OmniValue::Map(map))
    }

    fn read_key(&mut self) -> String {
        self.skip_ws();
        if matches!(self.peek(), Some('"'))
            && let Ok(OmniValue::String(value)) = self.parse_basic_string()
        {
            return value;
        }
        let start = self.pos;
        while !matches!(self.peek(), None | Some('=' | ',' | '}' | ' ' | '\t')) {
            let ch = self.s[self.pos..].chars().next().unwrap_or('\0');
            self.pos += ch.len_utf8();
        }
        self.s[start..self.pos].trim().to_owned()
    }

    fn parse_scalar(&mut self) -> Result<OmniValue, ConvertError> {
        let start = self.pos;
        while self.pos < self.s.len() {
            match self.s.as_bytes()[self.pos] {
                b',' | b']' | b'}' | b'\n' | b'\r' | b'#' => break,
                _ => self.pos += 1,
            }
        }
        let text = self.s[start..self.pos].trim();
        if text == "true" {
            return Ok(OmniValue::Bool(true));
        }
        if text == "false" {
            return Ok(OmniValue::Bool(false));
        }
        use crate::desktop::toml::{TomlValue, parser::parse_toml_number};
        match parse_toml_number(text) {
            Some(TomlValue::Integer(value)) => Ok(OmniValue::Integer(value)),
            Some(TomlValue::Float(value)) => Ok(OmniValue::Float(value)),
            _ => Ok(OmniValue::String(text.to_owned())),
        }
    }
}

use crate::core::omni::parser::parse_error_with_context;
pub(crate) fn describe_omni(input: &[u8]) -> Result<Vec<String>, ConvertError> {
    let val = crate::desktop::toml::parse_toml(input).map_err(|e| {
        parse_error_with_context(Format::Toml, input, e.offset, format!("{:?}", e.kind))
    })?;
    let mut tags = Vec::new();
    if let Some(s) = val.as_str() {
        tags.push(s.to_owned());
    }
    if let Some(i) = val.as_integer() {
        tags.push(i.to_string());
    }
    if let Some(f) = val.as_float() {
        tags.push(f.to_string());
    }
    if let Some(b) = val.as_bool() {
        tags.push(b.to_string());
    }
    if val.is_array() {
        tags.push("array".to_owned());
    }
    if val.is_table() {
        tags.push("table".to_owned());
    }
    Ok(tags)
}
