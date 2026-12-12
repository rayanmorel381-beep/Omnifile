use std::collections::{HashMap, HashSet};

use super::{
    lexer::Cursor,
    syntax::{self, Ref, Value},
    xref_stream,
};

#[derive(Clone, Copy)]
pub(in crate::desktop::pdf) enum Entry {
    Free,
    Regular(usize, usize),
    Packed(usize, usize),
}

pub(in crate::desktop::pdf) struct Index {
    pub(in crate::desktop::pdf) root: Ref,
    pub(in crate::desktop::pdf) entries: HashMap<usize, Entry>,
}

pub(in crate::desktop::pdf) struct Section {
    pub(in crate::desktop::pdf) entries: HashMap<usize, Entry>,
    pub(in crate::desktop::pdf) trailer: Value,
}

impl Index {
    pub(in crate::desktop::pdf) fn read(
        input: &[u8],
        remaining: &mut Option<usize>,
    ) -> Option<Self> {
        let mut offset = start(input)?;
        let mut visited = HashSet::new();
        let mut entries = HashMap::new();
        let mut root = None;
        loop {
            if visited.len() >= 256 || !visited.insert(offset) {
                return None;
            }
            let source = input.get(offset..)?;
            let mut section = if source.starts_with(b"xref") {
                let mut section = classic(source, remaining)?;
                if let Some(extra) = section.trailer.get(b"XRefStm") {
                    let extra = extra.number()?;
                    if !visited.insert(extra) {
                        return None;
                    }
                    let supplemental = xref_stream::read(input.get(extra..)?, remaining)?;
                    section.entries.extend(supplemental.entries);
                }
                section
            } else {
                xref_stream::read(source, remaining)?
            };
            if let Some(encryption) = section.trailer.get(b"Encrypt")
                && !matches!(encryption, Value::Null)
            {
                return None;
            }
            if root.is_none()
                && let Some(entry) = section.trailer.get(b"Root")
            {
                let Value::Ref(reference) = entry else {
                    return None;
                };
                root = Some(*reference);
            }
            for (object, entry) in section.entries.drain() {
                entries.entry(object).or_insert(entry);
            }
            match section.trailer.get(b"Prev") {
                Some(prev) => offset = prev.number()?,
                None => break,
            }
        }
        Some(Self {
            root: root?,
            entries,
        })
    }
}

pub(in crate::desktop::pdf) fn start(input: &[u8]) -> Option<usize> {
    let end = input.iter().rposition(|b| !b.is_ascii_whitespace())? + 1;
    let footer = input[..end].strip_suffix(b"%%EOF")?;
    let marker = footer.windows(9).rposition(|w| w == b"startxref")?;
    let mut cursor = Cursor::new(&footer[marker..]);
    if syntax::word(&mut cursor)? != b"startxref" {
        return None;
    }
    let offset = syntax::unsigned(syntax::word(&mut cursor)?)?;
    cursor.skip_whitespace();
    (offset < marker && cursor.is_eof()).then_some(offset)
}

fn classic(input: &[u8], remaining: &mut Option<usize>) -> Option<Section> {
    let mut cursor = Cursor::new(input);
    if syntax::word(&mut cursor)? != b"xref" {
        return None;
    }
    let mut entries = HashMap::new();
    loop {
        let word = syntax::word(&mut cursor)?;
        if word == b"trailer" {
            break;
        }
        let first = syntax::unsigned(word)?;
        let count = syntax::unsigned(syntax::word(&mut cursor)?)?;
        *remaining = (*remaining)?.checked_sub(count);
        (*remaining)?;
        for id in first..first.checked_add(count)? {
            let offset = syntax::unsigned(syntax::word(&mut cursor)?)?;
            let generation = syntax::unsigned(syntax::word(&mut cursor)?)?;
            let entry = match syntax::word(&mut cursor)? {
                b"f" => Entry::Free,
                b"n" => Entry::Regular(offset, generation),
                _ => return None,
            };
            if entries.insert(id, entry).is_some() {
                return None;
            }
        }
    }
    let trailer = syntax::value(&mut cursor, 0)?;
    matches!(trailer, Value::Dict(_)).then_some(Section { entries, trailer })
}
