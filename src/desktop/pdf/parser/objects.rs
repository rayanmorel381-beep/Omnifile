use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use super::{
    super::filters,
    lexer::Cursor,
    syntax::{self, Ref, Value},
    xref::{Entry, Index},
};

pub(in crate::desktop::pdf) struct Object<'a> {
    pub(in crate::desktop::pdf) value: Value,
    stream: Option<&'a [u8]>,
}

struct PackedObject<'a> {
    number: usize,
    value: Rc<Object<'a>>,
}

pub(in crate::desktop::pdf) struct Objects<'a> {
    input: &'a [u8],
    pub(in crate::desktop::pdf) index: Index,
    packed_bytes: Cell<usize>,
    packed: RefCell<HashMap<Ref, Vec<PackedObject<'a>>>>,
    cache: RefCell<HashMap<Ref, Rc<Object<'a>>>>,
}

impl<'a> Objects<'a> {
    pub(in crate::desktop::pdf) fn new(input: &'a [u8], index: Index) -> Self {
        Self {
            input,
            index,
            packed_bytes: Cell::new(32 * 1024 * 1024),
            packed: RefCell::default(),
            cache: RefCell::default(),
        }
    }

    pub(in crate::desktop::pdf) fn get(&self, reference: Ref) -> Option<Rc<Object<'a>>> {
        self.resolve(reference, 0)
    }

    fn resolve(&self, reference: Ref, depth: usize) -> Option<Rc<Object<'a>>> {
        if depth >= 32 {
            return None;
        }
        if let Some(found) = self.cache.borrow().get(&reference) {
            return Some(found.clone());
        }
        let resolved = match *self.index.entries.get(&reference.0)? {
            Entry::Regular(offset, generation) if reference.1 == generation => {
                let (found, value, remainder) = header(self.input.get(offset..)?)?;
                if found != reference {
                    return None;
                }
                let stream = if remainder.starts_with(b"stream") {
                    match value.get(b"Length")? {
                        Value::Ref(length) => {
                            let length = self.resolve(*length, depth + 1)?;
                            Some(stream_bytes(remainder, length.value.number()?)?)
                        }
                        n => Some(stream_bytes(remainder, n.number()?)?),
                    }
                } else {
                    if syntax::word(&mut Cursor::new(remainder)) != Some(b"endobj") {
                        return None;
                    }
                    None
                };
                Rc::new(Object { value, stream })
            }
            Entry::Packed(container, position) if reference.1 == 0 => {
                let container = Ref(container, 0);
                if !self.packed.borrow().contains_key(&container) {
                    let Entry::Regular(..) = self.index.entries.get(&container.0)? else {
                        return None;
                    };
                    let stream = self.resolve(container, depth + 1)?;
                    let values = unpack(&stream, self.index.entries.len(), &self.packed_bytes)?;
                    self.packed.borrow_mut().insert(container, values);
                }
                let packed = self.packed.borrow();
                let object = packed.get(&container)?.get(position)?;
                if object.number != reference.0 {
                    return None;
                }
                object.value.clone()
            }
            _ => return None,
        };
        self.cache.borrow_mut().insert(reference, resolved.clone());
        Some(resolved)
    }

    pub(in crate::desktop::pdf) fn with_value<T>(
        &self,
        v: &Value,
        f: impl FnOnce(&Value) -> Option<T>,
    ) -> Option<T> {
        match v {
            Value::Ref(r) => f(&self.get(*r)?.value),
            _ => f(v),
        }
    }
}

impl<'a> Object<'a> {
    pub(in crate::desktop::pdf) fn decode(&self) -> Option<std::borrow::Cow<'a, [u8]>> {
        filters::decode(&self.value, self.stream?)
    }
}

pub(in crate::desktop::pdf) fn header(input: &[u8]) -> Option<(Ref, Value, &[u8])> {
    let mut cursor = Cursor::new(input);
    let number = syntax::unsigned(syntax::word(&mut cursor)?)?;
    let generation = syntax::unsigned(syntax::word(&mut cursor)?)?;
    if syntax::word(&mut cursor)? != b"obj" {
        return None;
    }
    let value = syntax::value(&mut cursor, 0)?;
    cursor.skip_whitespace();
    Some((Ref(number, generation), value, &input[cursor.position()..]))
}

pub(in crate::desktop::pdf) fn stream_bytes(input: &[u8], length: usize) -> Option<&[u8]> {
    let input = input.strip_prefix(b"stream")?;
    let data = input
        .strip_prefix(b"\r\n")
        .or_else(|| input.strip_prefix(b"\n"))
        .or_else(|| input.strip_prefix(b"\r"))?;
    let mut trailer = Cursor::new(data.get(length..)?);
    if syntax::word(&mut trailer)? != b"endstream" || syntax::word(&mut trailer)? != b"endobj" {
        return None;
    }
    data.get(..length)
}

fn unpack<'a>(
    stream: &Object<'a>,
    max: usize,
    remaining: &Cell<usize>,
) -> Option<Vec<PackedObject<'a>>> {
    if stream.value.get(b"Type")?.name()? != b"ObjStm" {
        return None;
    }
    let first = stream.value.get(b"First")?.number()?;
    let n = stream.value.get(b"N")?.number()?;
    if n > max {
        return None;
    }
    let bytes = stream.decode()?;
    remaining.set(remaining.get().checked_sub(bytes.len())?);
    let mut table = Cursor::new(bytes.get(..first)?);
    let body = bytes.get(first..)?;
    let mut index = Vec::with_capacity(n);
    for _ in 0..n {
        let id = syntax::unsigned(syntax::word(&mut table)?)?;
        let offset = syntax::unsigned(syntax::word(&mut table)?)?;
        if index.last().is_some_and(|&(_, prev)| prev >= offset) {
            return None;
        }
        index.push((id, offset));
    }
    table.skip_whitespace();
    if !table.is_eof() {
        return None;
    }
    index
        .iter()
        .enumerate()
        .map(|(i, &(id, offset))| {
            let end = index.get(i + 1).map_or(body.len(), |&(_, offset)| offset);
            let mut cursor = Cursor::new(body.get(offset..end)?);
            let value = syntax::value(&mut cursor, 0)?;
            cursor.skip_whitespace();
            if !cursor.is_eof() {
                return None;
            }
            Some(PackedObject {
                number: id,
                value: Rc::new(Object {
                    value,
                    stream: None,
                }),
            })
        })
        .collect()
}
