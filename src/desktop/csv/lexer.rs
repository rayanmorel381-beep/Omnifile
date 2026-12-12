//! Low-level cursor utilities for scanning CSV input.

/// Tiny byte cursor used by the CSV parser to scan the input stream.
pub struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    /// Creates a new cursor positioned at the start of the input.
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

    /// Returns `true` when the cursor has reached the end of input.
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
}
