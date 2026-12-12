//! Line-based scanning helpers for Markdown documents.

use super::error::{MdError, MdErrorKind};

/// Single Markdown source line with its original indentation and offset.
#[derive(Clone, Copy)]
pub struct MdLine<'a> {
    pub content: &'a str,
    pub offset: usize,
    pub indent: usize,
}

/// Line cursor used by the Markdown block parser.
pub struct LineCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> LineCursor<'a> {
    /// Creates a new line cursor over the Markdown source bytes.
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    /// Returns the current byte offset.
    pub const fn position(&self) -> usize {
        self.pos
    }

    /// Peeks the current logical line without advancing the cursor.
    pub fn peek_line(&self) -> Result<Option<MdLine<'a>>, MdError> {
        if self.pos >= self.bytes.len() {
            return Ok(None);
        }
        let line_end = find_line_end(self.bytes, self.pos);
        let line_bytes = &self.bytes[self.pos..line_end];

        let mut indent = 0usize;
        while indent < line_bytes.len() && line_bytes[indent] == b' ' {
            indent += 1;
        }

        let content = core::str::from_utf8(line_bytes)
            .map_err(|_| MdError::new(MdErrorKind::InvalidUtf8, self.pos))?;

        Ok(Some(MdLine {
            content,
            offset: self.pos,
            indent,
        }))
    }

    /// Advances to the next physical line in the source document.
    pub fn advance_line(&mut self) {
        let line_end = find_line_end(self.bytes, self.pos);
        self.pos = if line_end < self.bytes.len() {
            line_end + 1
        } else {
            line_end
        };
    }
}

fn find_line_end(bytes: &[u8], mut start: usize) -> usize {
    while start < bytes.len() {
        if bytes[start] == b'\n' {
            return start;
        }
        start += 1;
    }
    bytes.len()
}
