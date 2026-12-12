use super::lexer::Cursor;
use super::strings;

#[derive(Clone, Copy, Hash, Eq, PartialEq)]
pub(in crate::desktop::pdf) struct Ref(pub usize, pub usize);

pub(in crate::desktop::pdf) enum Value {
    Null,
    Number(usize),
    Real(f64),
    Name(Vec<u8>),
    Bytes(Vec<u8>),
    Array(Vec<Value>),
    Dict(Vec<(Vec<u8>, Value)>),
    Ref(Ref),
    Atom,
}

impl Value {
    pub(in crate::desktop::pdf) fn get(&self, key: &[u8]) -> Option<&Self> {
        match self {
            Self::Dict(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, val)| val),
            _ => None,
        }
    }

    pub(in crate::desktop::pdf) fn name(&self) -> Option<&[u8]> {
        match self {
            Self::Name(name) => Some(name),
            _ => None,
        }
    }

    pub(in crate::desktop::pdf) fn number(&self) -> Option<usize> {
        match self {
            Self::Number(number) => Some(*number),
            _ => None,
        }
    }

    pub(in crate::desktop::pdf) fn number_or(&self, key: &[u8], default: usize) -> Option<usize> {
        self.get(key).map_or(Some(default), Self::number)
    }

    pub(in crate::desktop::pdf) fn real(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value as f64),
            Self::Real(value) => Some(*value),
            _ => None,
        }
    }

    pub(in crate::desktop::pdf) fn array(&self) -> Option<&[Self]> {
        match self {
            Self::Array(values) => Some(values),
            _ => None,
        }
    }
}

pub(in crate::desktop::pdf) fn value(cursor: &mut Cursor<'_>, depth: usize) -> Option<Value> {
    if depth >= 48 {
        return None;
    }
    cursor.skip_whitespace();
    let start = cursor.position();
    let bytes = cursor.bytes();
    match cursor.peek()? {
        b'<' if cursor.starts_with(b"<<") => {
            cursor.advance(2);
            let mut fields = Vec::new();
            loop {
                cursor.skip_whitespace();
                if cursor.starts_with(b">>") {
                    cursor.advance(2);
                    return Some(Value::Dict(fields));
                }
                fields.push((name(cursor)?, value(cursor, depth + 1)?));
            }
        }
        b'[' => {
            cursor.advance(1);
            let mut values = Vec::new();
            loop {
                cursor.skip_whitespace();
                if cursor.peek() == Some(b']') {
                    cursor.advance(1);
                    return Some(Value::Array(values));
                }
                values.push(value(cursor, depth + 1)?);
            }
        }
        b'/' => Some(Value::Name(name(cursor)?)),
        b'(' | b'<' => {
            let (value, end) = if bytes[start] == b'(' {
                strings::literal(bytes, start)?
            } else {
                strings::hex(bytes, start)?
            };
            cursor.advance(end - start);
            Some(Value::Bytes(value))
        }
        _ => {
            let token = word(cursor)?;
            if let Some(first) = unsigned(token) {
                let mut next = cursor.clone();
                if let Some(second) = word(&mut next).and_then(unsigned)
                    && word(&mut next) == Some(b"R")
                {
                    *cursor = next;
                    return Some(Value::Ref(Ref(first, second)));
                }
                Some(Value::Number(first))
            } else {
                Some(if token == b"null" {
                    Value::Null
                } else {
                    real(token).map_or(Value::Atom, Value::Real)
                })
            }
        }
    }
}

pub(in crate::desktop::pdf) fn word<'a>(cursor: &mut Cursor<'a>) -> Option<&'a [u8]> {
    cursor.skip_whitespace();
    let start = cursor.position();
    while cursor.peek().is_some_and(|b| !is_delimiter(b)) {
        cursor.advance(1);
    }
    (cursor.position() != start).then(|| &cursor.bytes()[start..cursor.position()])
}

pub(in crate::desktop::pdf) fn unsigned(bytes: &[u8]) -> Option<usize> {
    std::str::from_utf8(bytes).ok()?.parse().ok()
}

pub(in crate::desktop::pdf) fn real(bytes: &[u8]) -> Option<f64> {
    if !bytes.iter().any(u8::is_ascii_digit)
        || bytes
            .iter()
            .any(|b| !b.is_ascii_digit() && !matches!(b, b'+' | b'-' | b'.'))
    {
        return None;
    }
    let number: f64 = std::str::from_utf8(bytes).ok()?.parse().ok()?;
    number.is_finite().then_some(number)
}

pub(in crate::desktop::pdf) fn is_delimiter(b: u8) -> bool {
    matches!(b, 0 | 9 | 10 | 12 | 13 | 32) || b"()<>[]{}/%".contains(&b)
}

fn name(cursor: &mut Cursor<'_>) -> Option<Vec<u8>> {
    if cursor.next()? != b'/' {
        return None;
    }
    let mut name = Vec::new();
    while let Some(b) = cursor.peek().filter(|&b| !is_delimiter(b)) {
        cursor.advance(1);
        if b == b'#' {
            let pos = cursor.position();
            let digits = cursor.bytes().get(pos..pos + 2)?;
            name.push(u8::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()?);
            cursor.advance(2);
        } else {
            name.push(b);
        }
    }
    Some(name)
}
