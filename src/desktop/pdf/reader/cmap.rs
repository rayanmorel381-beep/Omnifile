use std::collections::HashMap;

use super::{
    super::parser::lexer::Cursor,
    super::parser::syntax::{self, Value},
};

const MAX_MAPPINGS: usize = 65_536;

#[derive(Default)]
pub(super) struct CMap {
    codes: HashMap<(u8, u32), String>,
    spaces: Vec<(u8, u32, u32)>,
    weight: usize,
}

impl CMap {
    pub(super) fn read(bytes: &[u8]) -> Option<Self> {
        let mut cursor = Cursor::new(bytes);
        let mut cmap = Self::default();
        let mut count = 0;
        while !cursor.is_eof() {
            cursor.skip_whitespace();
            if cursor.is_eof() {
                break;
            }
            if let Some(token) = syntax::word(&mut cursor) {
                match token {
                    b"begincodespacerange" => {
                        if cmap.spaces.len().checked_add(count)? > 256 {
                            return None;
                        }
                        for _ in 0..count {
                            cmap.spaces.push(range(&mut cursor)?);
                        }
                        if syntax::word(&mut cursor)? != b"endcodespacerange" {
                            return None;
                        }
                    }
                    b"beginbfchar" => {
                        cmap.reserve(count)?;
                        for _ in 0..count {
                            let key = code(&bytes_value(&mut cursor)?)?;
                            let text = utf16(&bytes_value(&mut cursor)?)?;
                            cmap.insert(key, text)?;
                        }
                        if syntax::word(&mut cursor)? != b"endbfchar" {
                            return None;
                        }
                    }
                    b"beginbfrange" => {
                        if count > MAX_MAPPINGS {
                            return None;
                        }
                        for _ in 0..count {
                            cmap.read_range(&mut cursor)?;
                        }
                        if syntax::word(&mut cursor)? != b"endbfrange" {
                            return None;
                        }
                    }
                    b"usecmap" => return None,
                    _ => {}
                }
                count = syntax::unsigned(token).unwrap_or(0);
            } else {
                syntax::value(&mut cursor, 0)?;
                count = 0;
            }
        }
        (!cmap.codes.is_empty()).then_some(cmap)
    }

    pub(super) fn decode(&self, mut bytes: &[u8], max: usize) -> Option<String> {
        let mut text = String::new();
        while !bytes.is_empty() {
            let mut found = false;
            for take in 1..=bytes.len().min(4) {
                let Some((len, id)) = code(&bytes[..take]) else {
                    break;
                };
                let mapped = self.codes.get(&(len, id));
                if mapped.is_some()
                    || self
                        .spaces
                        .iter()
                        .any(|&(width, a, b)| width == len && (a..=b).contains(&id))
                {
                    let fragment = mapped.map_or("\u{fffd}", String::as_str);
                    if text.len().checked_add(fragment.len())? > max {
                        return None;
                    }
                    text.push_str(fragment);
                    bytes = &bytes[take..];
                    found = true;
                    break;
                }
            }
            if !found {
                if text.len().checked_add(3)? > max {
                    return None;
                }
                text.push('\u{fffd}');
                bytes = &bytes[1..];
            }
        }
        Some(text)
    }

    pub(super) fn weight(&self) -> usize {
        self.weight
    }

    fn insert(&mut self, code: (u8, u32), text: String) -> Option<()> {
        self.weight = self.weight.checked_add(text.len() + 64)?;
        if self.weight > 8 * 1024 * 1024 {
            return None;
        }
        self.codes.insert(code, text);
        Some(())
    }

    fn reserve(&self, count: usize) -> Option<()> {
        (self.codes.len().checked_add(count)? <= MAX_MAPPINGS).then_some(())
    }

    fn read_range(&mut self, cursor: &mut Cursor<'_>) -> Option<()> {
        let (len, low, high) = range(cursor)?;
        let count = usize::try_from(u64::from(high) - u64::from(low) + 1).ok()?;
        self.reserve(count)?;
        match syntax::value(cursor, 0)? {
            Value::Bytes(mut start) => {
                for id in low..=high {
                    self.insert((len, id), utf16(&start)?)?;
                    if id != high {
                        increment(&mut start)?;
                    }
                }
            }
            Value::Array(values) if values.len() == count => {
                for (id, target) in (low..=high).zip(values) {
                    let Value::Bytes(bytes) = target else {
                        return None;
                    };
                    self.insert((len, id), utf16(&bytes)?)?;
                }
            }
            _ => return None,
        }
        Some(())
    }
}

fn range(cursor: &mut Cursor<'_>) -> Option<(u8, u32, u32)> {
    let (len, low) = code(&bytes_value(cursor)?)?;
    let (other, high) = code(&bytes_value(cursor)?)?;
    (len == other && low <= high).then_some((len, low, high))
}

fn code(bytes: &[u8]) -> Option<(u8, u32)> {
    if !(1..=4).contains(&bytes.len()) {
        return None;
    }
    Some((
        bytes.len() as u8,
        bytes.iter().fold(0, |n, &b| (n << 8) | u32::from(b)),
    ))
}

fn bytes_value(cursor: &mut Cursor<'_>) -> Option<Vec<u8>> {
    match syntax::value(cursor, 0)? {
        Value::Bytes(bytes) => Some(bytes),
        _ => None,
    }
}

fn utf16(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() || bytes.len() > 512 || !bytes.len().is_multiple_of(2) {
        return None;
    }
    char::decode_utf16(
        bytes
            .chunks_exact(2)
            .map(|b| u16::from_be_bytes([b[0], b[1]])),
    )
    .collect::<Result<String, _>>()
    .ok()
}

fn increment(bytes: &mut [u8]) -> Option<()> {
    for byte in bytes.iter_mut().rev() {
        *byte = byte.wrapping_add(1);
        if *byte != 0 {
            return Some(());
        }
    }
    None
}
