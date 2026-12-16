use super::lexer::{BoxView, Boxes, be32, be64, four};
use super::value::Atom;
use crate::api::{ConvertError, OmniValue as V};
use crate::core::omni::errors::invalid_mp4 as invalid;
use std::collections::BTreeSet;

pub(super) fn read(atoms: &[Atom]) -> Result<Vec<V>, ConvertError> {
    let mut movies = atoms.iter().filter(|a| &a.kind == b"moov");
    let movie = movies.next().ok_or_else(|| invalid("missing movie box"))?;
    if movies.next().is_some() {
        return Err(invalid("multiple movie boxes"));
    }
    let mut brands = atoms.iter().filter(|a| &a.kind == b"ftyp");
    let brand = brands
        .next()
        .ok_or_else(|| invalid("missing file type box"))?
        .raw();
    if brands.next().is_some() || brand.len() < 8 || brand.len() % 4 != 0 {
        return Err(invalid("invalid file type box"));
    }
    let media: Vec<_> = atoms
        .iter()
        .filter(|a| &a.kind == b"mdat")
        .map(|a| a.raw().len())
        .collect();
    if media.is_empty() {
        return Err(invalid("missing media data"));
    }
    let mut ids = BTreeSet::new();
    let mut result = Vec::new();
    for track in movie.children().iter().filter(|a| &a.kind == b"trak") {
        let (id, fields) = describe(track, &media)?;
        if id == 0 || !ids.insert(id) {
            return Err(invalid("duplicate or invalid track id"));
        }
        result.push(fields);
    }
    if result.is_empty() {
        return Err(invalid("missing tracks"));
    }
    Ok(result)
}

fn desc<'a>(atom: &'a Atom, kind: &[u8; 4]) -> Result<&'a Atom, ConvertError> {
    let mut iter = atom.children().iter().filter(|a| &a.kind == kind);
    let result = iter
        .next()
        .ok_or_else(|| invalid("missing required track box"))?;
    if iter.next().is_some() {
        return Err(invalid("duplicate required track box"));
    }
    Ok(result)
}

fn describe(track: &Atom, media: &[usize]) -> Result<(u32, V), ConvertError> {
    let header = desc(track, b"tkhd")?.raw();
    let id = be32(
        header,
        match header.first() {
            Some(0) => 12,
            Some(1) => 20,
            _ => return Err(invalid("unknown track header version")),
        },
    )?;
    let mdia = desc(track, b"mdia")?;
    let header = desc(mdia, b"mdhd")?.raw();
    let (timescale, duration) = match header.first() {
        Some(0) => (be32(header, 12)?, u64::from(be32(header, 16)?)),
        Some(1) => (be32(header, 20)?, be64(header, 24)?),
        _ => return Err(invalid("unknown media header version")),
    };
    if timescale == 0 {
        return Err(invalid("media time scale must be nonzero"));
    }
    let handler = four(desc(mdia, b"hdlr")?.raw(), 8)?;
    let minf = desc(mdia, b"minf")?;
    let dref = desc(desc(minf, b"dinf")?, b"dref")?.raw();
    let number = be32(dref, 4)? as usize;
    let mut entries = Boxes::new(&dref[8..]);
    let mut refs = 0;
    while let Some(BoxView { kind, data, .. }) = entries.next()? {
        if &kind != b"url " || data != [0, 0, 0, 1] {
            return Err(invalid("unsupported external media data reference"));
        }
        refs += 1;
    }
    if refs != number {
        return Err(invalid("invalid data references count"));
    }
    let (codecs, n, chunks) = super::samples::validate(desc(minf, b"stbl")?, media, refs)?;
    let value = V::Map(vec![
        ("id".into(), V::Integer(i64::from(id))),
        ("handler".into(), label(&handler)),
        ("timescale".into(), V::Integer(i64::from(timescale))),
        (
            "duration_ticks".into(),
            i64::try_from(duration)
                .map(V::Integer)
                .unwrap_or_else(|_| V::String(duration.to_string())),
        ),
        (
            "codecs".into(),
            V::Array(codecs.iter().map(label).collect()),
        ),
        ("sample_count".into(), V::Integer(n as i64)),
        ("chunk_count".into(), V::Integer(chunks as i64)),
    ]);
    Ok((id, value))
}

fn label(bytes: &[u8; 4]) -> V {
    V::String(String::from_utf8_lossy(bytes).into_owned())
}
