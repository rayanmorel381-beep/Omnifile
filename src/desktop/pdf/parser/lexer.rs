#[derive(Clone)]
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

    pub const fn bytes(&self) -> &'a [u8] {
        self.bytes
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

    pub fn next(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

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
