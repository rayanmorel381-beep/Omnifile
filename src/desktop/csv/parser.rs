//! CSV parser implementation and resource-limiting controls.

use super::error::{CsvError, CsvErrorKind};
use super::lexer::Cursor;
use super::value::CsvValue;

/// Resource limits used to bound CSV parsing on large or untrusted input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsvLimits {
    /// Maximum number of rows accepted in the input.
    pub max_rows: usize,
    /// Maximum number of columns accepted per row.
    pub max_columns: usize,
    /// Maximum length allowed for a single field.
    pub max_field_len: usize,
    /// Maximum total number of table-related nodes accepted during parsing.
    pub max_node_count: usize,
}

/// Conservative default limits for CSV parsing and validation.
pub const DEFAULT_CSV_LIMITS: CsvLimits = CsvLimits {
    max_rows: 1_000_000,
    max_columns: 16_384,
    max_field_len: 64 * 1024,
    max_node_count: 2_000_000,
};

/// Stateful zero-copy CSV parser configured through [`CsvLimits`].
pub struct CsvParser<'a> {
    cursor: Cursor<'a>,
    limits: CsvLimits,
    rows_seen: usize,
    nodes_seen: usize,
}

impl<'a> CsvParser<'a> {
    /// Creates a parser with [`DEFAULT_CSV_LIMITS`].
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self {
            cursor: Cursor::new(bytes),
            limits: DEFAULT_CSV_LIMITS,
            rows_seen: 0,
            nodes_seen: 0,
        }
    }

    /// Replaces the active parser limits.
    pub const fn limits(mut self, limits: CsvLimits) -> Self {
        self.limits = limits;
        self
    }

    pub const fn with_limits(self, limits: CsvLimits) -> Self {
        self.limits(limits)
    }

    /// Parses the full CSV document and returns a top-level [`CsvValue`].
    pub fn parse(mut self) -> Result<CsvValue<'a>, CsvError> {
        self.parse_all()?;
        Ok(CsvValue::Table)
    }

    /// Validates the input without retaining parsed field values.
    pub fn validate(mut self) -> Result<(), CsvError> {
        self.parse_all()
    }

    /// Reads the next CSV record with the same limits as full validation.
    pub fn next_record(&mut self) -> Result<Option<Vec<String>>, CsvError> {
        if self.cursor.is_eof() {
            return Ok(None);
        }
        let mut fields = Vec::new();
        self.parse_row(|raw| {
            let value = match raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                Some(quoted) => quoted.replace("\"\"", "\""),
                None => raw.to_owned(),
            };
            fields.push(value);
        })?;
        Ok(Some(fields))
    }

    fn parse_all(&mut self) -> Result<(), CsvError> {
        if self.cursor.is_eof() {
            return Ok(());
        }

        loop {
            self.parse_row(|_| {})?;
            if self.cursor.is_eof() {
                return Ok(());
            }
        }
    }

    fn parse_row(&mut self, mut field: impl FnMut(&str)) -> Result<(), CsvError> {
        self.rows_seen = self.rows_seen.saturating_add(1);
        if self.rows_seen > self.limits.max_rows {
            return Err(CsvError::new(
                CsvErrorKind::MaxRowsExceeded,
                self.cursor.position(),
            ));
        }

        let mut cols = 0usize;

        loop {
            let start = self.cursor.position();
            self.parse_field()?;
            let raw = core::str::from_utf8(&self.cursor.bytes()[start..self.cursor.position()])
                .map_err(|_| CsvError::new(CsvErrorKind::InvalidUtf8, start))?;
            field(raw);
            cols = cols.saturating_add(1);
            if cols > self.limits.max_columns {
                return Err(CsvError::new(
                    CsvErrorKind::MaxColumnsExceeded,
                    self.cursor.position(),
                ));
            }

            match self.cursor.peek() {
                Some(b',') => {
                    self.cursor.advance(1);
                    continue;
                }
                Some(b'\n') => {
                    self.cursor.advance(1);
                    break;
                }
                Some(b'\r') => {
                    self.cursor.advance(1);
                    if self.cursor.peek() == Some(b'\n') {
                        self.cursor.advance(1);
                    }
                    break;
                }
                None => break,
                _ => {
                    return Err(CsvError::new(
                        CsvErrorKind::TrailingCharactersAfterQuote,
                        self.cursor.position(),
                    ));
                }
            }
        }

        Ok(())
    }

    fn parse_field(&mut self) -> Result<(), CsvError> {
        self.nodes_seen = self.nodes_seen.saturating_add(1);
        if self.nodes_seen > self.limits.max_node_count {
            return Err(CsvError::new(
                CsvErrorKind::MaxNodeCountExceeded,
                self.cursor.position(),
            ));
        }

        match self.cursor.peek() {
            Some(b'"') => self.parse_quoted_field(),
            _ => self.parse_unquoted_field(),
        }
    }

    fn parse_unquoted_field(&mut self) -> Result<(), CsvError> {
        let start = self.cursor.position();

        while let Some(b) = self.cursor.peek() {
            if b == b',' || b == b'\n' || b == b'\r' {
                break;
            }
            if b == b'"' {
                return Err(CsvError::new(
                    CsvErrorKind::UnexpectedQuote,
                    self.cursor.position(),
                ));
            }
            self.cursor.advance(1);
        }

        let end = self.cursor.position();
        let len = end.saturating_sub(start);
        if len > self.limits.max_field_len {
            return Err(CsvError::new(CsvErrorKind::MaxFieldLengthExceeded, start));
        }

        core::str::from_utf8(&self.cursor.bytes()[start..end])
            .map_err(|_| CsvError::new(CsvErrorKind::InvalidUtf8, start))?;

        Ok(())
    }

    fn parse_quoted_field(&mut self) -> Result<(), CsvError> {
        let quote_start = self.cursor.position();
        self.cursor.next();
        let content_start = self.cursor.position();

        loop {
            let b = self.cursor.next().ok_or(CsvError::new(
                CsvErrorKind::UnterminatedQuotedField,
                quote_start,
            ))?;

            if b == b'"' {
                if self.cursor.peek() == Some(b'"') {
                    self.cursor.advance(1);
                    continue;
                }
                break;
            }
        }

        let content_end = self.cursor.position().saturating_sub(1);
        let len = content_end.saturating_sub(content_start);
        if len > self.limits.max_field_len {
            return Err(CsvError::new(
                CsvErrorKind::MaxFieldLengthExceeded,
                content_start,
            ));
        }

        core::str::from_utf8(&self.cursor.bytes()[content_start..content_end])
            .map_err(|_| CsvError::new(CsvErrorKind::InvalidUtf8, content_start))?;

        match self.cursor.peek() {
            Some(b',') | Some(b'\n') | Some(b'\r') | None => Ok(()),
            Some(_) => Err(CsvError::new(
                CsvErrorKind::TrailingCharactersAfterQuote,
                self.cursor.position(),
            )),
        }
    }
}

/// Parses CSV input using [`DEFAULT_CSV_LIMITS`].
pub fn parse_csv(bytes: &[u8]) -> Result<CsvValue<'_>, CsvError> {
    CsvParser::new(bytes).parse()
}

pub fn parse_csv_with_limits(bytes: &[u8], limits: CsvLimits) -> Result<CsvValue<'_>, CsvError> {
    CsvParser::new(bytes).with_limits(limits).parse()
}

/// Performs fast CSV validation without materializing the result tree.
pub fn validate_csv(bytes: &[u8]) -> Result<(), CsvError> {
    CsvParser::new(bytes).validate()
}

/// Reads and validates a CSV file from disk.
pub fn validate_csv_file(path: &std::path::Path) -> Result<(), CsvError> {
    let bytes = std::fs::read(path).map_err(|_| CsvError::new(CsvErrorKind::IoError, 0))?;
    validate_csv(&bytes)
}

/// Performs stricter CSV validation, including header and column-count checks.
pub fn strict_validate_csv(bytes: &[u8]) -> Result<(), CsvError> {
    validate_csv(bytes)?;

    let mut counts = csv_row_column_counts(bytes)?;
    if counts.is_empty() {
        return Ok(());
    }

    let (header_offset, expected) = counts.remove(0);
    validate_header_row(bytes, header_offset, expected)?;

    for (offset, count) in counts {
        if count != expected {
            return Err(CsvError::new(CsvErrorKind::InconsistentColumnCount, offset));
        }
    }

    Ok(())
}

fn validate_header_row(bytes: &[u8], row_start: usize, expected: usize) -> Result<(), CsvError> {
    let fields = split_csv_row(bytes, row_start)?;
    if fields.len() != expected {
        return Err(CsvError::new(
            CsvErrorKind::InconsistentColumnCount,
            row_start,
        ));
    }

    let mut seen = Vec::new();
    for field in fields {
        let normalized = field.trim().trim_start_matches('\u{feff}');
        if normalized.is_empty() || seen.iter().any(|existing| existing == normalized) {
            return Err(CsvError::new(
                CsvErrorKind::InconsistentColumnCount,
                row_start,
            ));
        }
        seen.push(normalized.to_owned());
    }

    Ok(())
}

fn split_csv_row(bytes: &[u8], row_start: usize) -> Result<Vec<String>, CsvError> {
    let mut fields = Vec::new();
    let mut current = Vec::new();
    let mut in_quotes = false;
    let mut idx = row_start;

    while idx < bytes.len() {
        let byte = bytes[idx];
        if in_quotes {
            match byte {
                b'"' => {
                    if idx + 1 < bytes.len() && bytes[idx + 1] == b'"' {
                        current.push(b'"');
                        idx += 2;
                    } else {
                        in_quotes = false;
                        idx += 1;
                    }
                }
                b => {
                    current.push(b);
                    idx += 1;
                }
            }
            continue;
        }

        match byte {
            b'"' => {
                in_quotes = true;
                idx += 1;
            }
            b',' => {
                fields.push(
                    String::from_utf8(core::mem::take(&mut current))
                        .map_err(|_| CsvError::new(CsvErrorKind::InvalidUtf8, row_start))?,
                );
                idx += 1;
            }
            b'\n' | b'\r' => {
                fields.push(
                    String::from_utf8(current)
                        .map_err(|_| CsvError::new(CsvErrorKind::InvalidUtf8, row_start))?,
                );
                return Ok(fields);
            }
            b => {
                current.push(b);
                idx += 1;
            }
        }
    }

    if in_quotes {
        return Err(CsvError::new(
            CsvErrorKind::UnterminatedQuotedField,
            row_start,
        ));
    }

    fields.push(
        String::from_utf8(current)
            .map_err(|_| CsvError::new(CsvErrorKind::InvalidUtf8, row_start))?,
    );
    Ok(fields)
}

fn csv_row_column_counts(bytes: &[u8]) -> Result<Vec<(usize, usize)>, CsvError> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }

    let mut rows = Vec::new();
    let mut cols = 1usize;
    let mut row_start = 0usize;
    let mut saw_content = false;
    let mut in_quotes = false;
    let mut idx = 0usize;

    while idx < bytes.len() {
        let b = bytes[idx];
        if in_quotes {
            if b == b'"' {
                if idx + 1 < bytes.len() && bytes[idx + 1] == b'"' {
                    idx += 2;
                    saw_content = true;
                    continue;
                }
                in_quotes = false;
            }
            saw_content = true;
            idx += 1;
            continue;
        }

        match b {
            b'"' => {
                in_quotes = true;
                saw_content = true;
                idx += 1;
            }
            b',' => {
                cols = cols.saturating_add(1);
                saw_content = true;
                idx += 1;
            }
            b'\n' => {
                if saw_content || cols > 1 {
                    rows.push((row_start, cols));
                }
                cols = 1;
                saw_content = false;
                row_start = idx.saturating_add(1);
                idx += 1;
            }
            b'\r' => {
                if saw_content || cols > 1 {
                    rows.push((row_start, cols));
                }
                cols = 1;
                saw_content = false;
                if idx + 1 < bytes.len() && bytes[idx + 1] == b'\n' {
                    row_start = idx.saturating_add(2);
                    idx += 2;
                } else {
                    row_start = idx.saturating_add(1);
                    idx += 1;
                }
            }
            _ => {
                saw_content = true;
                idx += 1;
            }
        }
    }

    if in_quotes {
        return Err(CsvError::new(
            CsvErrorKind::UnterminatedQuotedField,
            row_start,
        ));
    }

    if saw_content || cols > 1 {
        rows.push((row_start, cols));
    }

    Ok(rows)
}

/// Extracts lightweight tags from the first row of a CSV text input.
pub fn csv_field_tags(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let root = CsvValue::Table;
    if root.is_table() {
        out.push("table".to_owned());
    }
    if root.is_record() {
        out.push("record".to_owned());
    }
    if root.as_field().is_some() {
        out.push("field".to_owned());
    }
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let rec = CsvValue::Record;
        if rec.is_record() {
            out.push("record".to_owned());
        }
        let fv = CsvValue::Field(trimmed);
        if let Some(s) = fv.as_field() {
            out.push(s.to_owned());
        }
    }
    out
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::value::OmniValue;

pub(crate) fn parse_csv_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    let mut records = crate::desktop::csv::CsvParser::new(input);
    let at = |error: crate::desktop::csv::CsvError| {
        let pos = error.line_column(input);
        ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
    };
    let headers = records.next_record().map_err(at)?.unwrap_or_default();
    let mut rows = Vec::new();
    while let Some(row) = records.next_record().map_err(at)? {
        rows.push(row.into_iter().map(OmniValue::String).collect());
    }
    Ok(OmniValue::Table { headers, rows })
}

pub(crate) fn validate_csv_omni(input: &[u8]) -> Result<(), ConvertError> {
    crate::desktop::csv::validate_csv(input).map_err(|error| {
        let pos = error.line_column(input);
        ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
    })
}

use crate::core::omni::parser::Format;
use crate::core::omni::parser::parse_error_with_context;
use crate::core::omni::parser::utf8_error;
pub(crate) fn describe_omni(input: &[u8]) -> Result<Vec<String>, ConvertError> {
    let text = core::str::from_utf8(input).map_err(|e| utf8_error(Format::Csv, input, e))?;
    crate::desktop::csv::parse_csv(input).map_err(|e| {
        parse_error_with_context(Format::Csv, input, e.offset, format!("{:?}", e.kind))
    })?;
    Ok(crate::desktop::csv::parser::csv_field_tags(text))
}
