use crate::core::omni::errors::{TomlError, TomlErrorKind};

pub struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    pub const fn position(&self) -> usize {
        self.pos
    }

    pub const fn is_eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    pub fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    pub fn advance(&mut self, n: usize) {
        self.pos = core::cmp::min(self.pos.saturating_add(n), self.bytes.len());
    }

    pub fn next_byte(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    pub fn skip_whitespace_inline(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.pos += 1;
        }
    }

    pub fn skip_whitespace_and_newlines(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    pub fn skip_comment_and_newline(&mut self) {
        self.skip_whitespace_inline();
        if self.peek() == Some(b'#') {
            while !matches!(self.peek(), Some(b'\n') | None) {
                self.pos += 1;
            }
        }
        if self.peek() == Some(b'\r') {
            self.pos += 1;
        }
        if self.peek() == Some(b'\n') {
            self.pos += 1;
        }
    }

    pub fn read_bare_key(&mut self) -> Result<&'a str, TomlError> {
        let start = self.pos;
        while let Some(b) = self.peek() {
            if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(TomlError::new(TomlErrorKind::InvalidKey, self.pos));
        }
        core::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| TomlError::new(TomlErrorKind::InvalidUtf8, start))
    }

    pub fn read_basic_string(&mut self) -> Result<&'a str, TomlError> {
        let start_pos = self.pos;
        self.pos += 1;
        let content_start = self.pos;
        loop {
            match self.peek() {
                None => return Err(TomlError::new(TomlErrorKind::UnterminatedString, start_pos)),
                Some(b'"') => {
                    let end = self.pos;
                    self.pos += 1;
                    let raw = core::str::from_utf8(&self.bytes[content_start..end])
                        .map_err(|_| TomlError::new(TomlErrorKind::InvalidUtf8, content_start))?;
                    return Ok(raw);
                }
                Some(b'\\') => {
                    self.pos += 1;
                    match self.peek() {
                        Some(b'"' | b'\\' | b'n' | b't' | b'r' | b'b' | b'f') => {
                            self.pos += 1;
                        }
                        Some(marker @ (b'u' | b'U')) => {
                            self.pos += 1;
                            let count = if marker == b'u' { 4 } else { 8 };
                            self.read_unicode_escape(count)?;
                        }
                        _ => return Err(TomlError::new(TomlErrorKind::InvalidEscape, self.pos)),
                    }
                }
                Some(_) => {
                    self.pos += 1;
                }
            }
        }
    }

    fn read_unicode_escape(&mut self, count: usize) -> Result<(), TomlError> {
        let start = self.pos;
        let error = || TomlError::new(TomlErrorKind::InvalidEscape, start);
        let bytes = self.bytes.get(start..start + count).ok_or_else(error)?;
        if !bytes.iter().all(u8::is_ascii_hexdigit) {
            return Err(error());
        }
        let digits = core::str::from_utf8(bytes).map_err(|_| error())?;
        let scalar = u32::from_str_radix(digits, 16).map_err(|_| error())?;
        char::from_u32(scalar).ok_or_else(error)?;
        self.pos += count;
        Ok(())
    }

    pub fn read_literal_string(&mut self) -> Result<&'a str, TomlError> {
        let start_pos = self.pos;
        self.pos += 1;
        let content_start = self.pos;
        loop {
            match self.peek() {
                None => return Err(TomlError::new(TomlErrorKind::UnterminatedString, start_pos)),
                Some(b'\'') => {
                    let end = self.pos;
                    self.pos += 1;
                    let raw = core::str::from_utf8(&self.bytes[content_start..end])
                        .map_err(|_| TomlError::new(TomlErrorKind::InvalidUtf8, content_start))?;
                    return Ok(raw);
                }
                Some(_) => {
                    self.pos += 1;
                }
            }
        }
    }

    pub fn read_string(&mut self) -> Result<&'a str, TomlError> {
        match self.peek() {
            Some(b'"') => self.read_basic_string(),
            Some(b'\'') => self.read_literal_string(),
            _ => Err(TomlError::new(TomlErrorKind::InvalidString, self.pos)),
        }
    }

    pub fn read_key(&mut self) -> Result<&'a str, TomlError> {
        match self.peek() {
            Some(b'"') => self.read_basic_string(),
            Some(b'\'') => self.read_literal_string(),
            _ => self.read_bare_key(),
        }
    }

    pub fn read_number_or_date_raw(&mut self) -> &'a str {
        let start = self.pos;
        while let Some(b) = self.peek() {
            if b.is_ascii_alphanumeric()
                || matches!(b, b'+' | b'-' | b'.' | b'_' | b':' | b'T' | b'Z')
            {
                self.pos += 1;
            } else {
                break;
            }
        }
        core::str::from_utf8(&self.bytes[start..self.pos]).unwrap_or("")
    }

    pub fn expect(&mut self, expected: u8) -> Result<(), TomlError> {
        match self.peek() {
            Some(b) if b == expected => {
                self.pos += 1;
                Ok(())
            }
            Some(_) => Err(TomlError::new(TomlErrorKind::UnexpectedToken, self.pos)),
            None => Err(TomlError::new(TomlErrorKind::Eof, self.pos)),
        }
    }

    pub fn try_consume(&mut self, expected: u8) -> bool {
        if self.peek() == Some(expected) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
}
