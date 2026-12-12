//! Low-level cursor utilities for scanning PDF bytes.

/// Byte cursor used by the lightweight PDF parser.
#[derive(Clone)]
pub struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    /// Creates a new cursor positioned at the start of the byte stream.
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    /// Returns the current byte offset.
    pub const fn position(&self) -> usize {
        self.pos
    }

    /// Returns the original byte slice being scanned.
    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Returns `true` when the cursor has reached the end of the PDF bytes.
    pub const fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    /// Peeks the current byte without consuming it.
    pub fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    /// Advances by up to `n` bytes, saturating at end-of-input.
    pub fn advance(&mut self, n: usize) {
        self.pos = core::cmp::min(self.pos.saturating_add(n), self.bytes.len());
    }

    /// Consumes and returns the next byte.
    pub fn next(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    /// Skips whitespace and comment runs that are insignificant to structural parsing.
    pub fn skip_whitespace(&mut self) {
        while let Some(b) = self.peek() {
            match b {
                b' ' | b'\t' | b'\n' | b'\r' | 0x00 | 0x0C => self.advance(1),
                b'%' => {
                    self.advance(1);
                    while let Some(c) = self.peek() {
                        if c == b'\n' || c == b'\r' {
                            break;
                        }
                        self.advance(1);
                    }
                }
                _ => break,
            }
        }
    }

    /// Returns `true` when the remaining input begins with `prefix`.
    pub fn starts_with(&self, prefix: &[u8]) -> bool {
        self.bytes
            .get(self.pos..)
            .is_some_and(|s| s.starts_with(prefix))
    }
}

use super::syntax;

pub(in crate::desktop::pdf) fn skip_inline_image(cursor: &mut Cursor<'_>) -> Option<()> {
    loop {
        cursor.skip_whitespace();
        match syntax::word(cursor) {
            Some(b"ID") => break,
            Some(_) => {}
            None => {
                syntax::value(cursor, 0)?;
            }
        }
    }
    let pos = cursor.position();
    let data = cursor.bytes().get(pos..)?;
    let offset = data.windows(4).position(|w| {
        w[0].is_ascii_whitespace() && &w[1..3] == b"EI" && syntax::is_delimiter(w[3])
    })?;
    cursor.advance(offset + 3);
    Some(())
}
