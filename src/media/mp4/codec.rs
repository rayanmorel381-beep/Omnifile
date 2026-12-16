use super::{interchange, parser, track, writer};
use crate::api::{ConvertError, ExchangeError, ExchangeResult, OmniValue as V};
use crate::core::omni::errors::invalid_mp4 as invalid;

pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    let (atoms, _) =
        parser::read(input).map_err(|_| ExchangeError::Invalid("invalid or unsupported MP4"))?;
    writer::write(&atoms).map_err(|_| ExchangeError::Invalid("cannot normalize MP4"))
}

pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    read(input)
}

type ProfileCheck = fn(&[u8], &[V]) -> Result<(), ConvertError>;

pub(crate) fn parse_omni(input: &[u8]) -> Result<V, ConvertError> {
    parse_as(input, "mp4", |_, _| Ok(()))
}

pub(in crate::media) fn parse_as(
    input: &[u8],
    kind: &str,
    check: ProfileCheck,
) -> Result<V, ConvertError> {
    let (atoms, tracks) = parser::read(input)?;
    check(brand(&atoms), &tracks)?;
    Ok(V::Map(vec![
        ("container".into(), V::String(kind.into())),
        ("tracks".into(), V::Array(tracks)),
        (
            "boxes".into(),
            V::Array(atoms.iter().map(interchange::encode).collect()),
        ),
    ]))
}

pub(crate) fn write_omni(value: &V) -> Result<Vec<u8>, ConvertError> {
    write_as(value, "mp4", |_, _| Ok(()))
}

pub(in crate::media) fn write_as(
    value: &V,
    kind: &str,
    check: ProfileCheck,
) -> Result<Vec<u8>, ConvertError> {
    if !matches!(interchange::field(value, "container")?, V::String(actual) if actual == kind) {
        return Err(invalid("unexpected interchange container kind"));
    }
    let atoms = interchange::decode(interchange::field(value, "boxes")?)?;
    check(brand(&atoms), &track::read(&atoms)?)?;
    writer::write(&atoms)
}

fn brand(atoms: &[super::value::Atom]) -> &[u8] {
    atoms
        .iter()
        .find(|atom| &atom.kind == b"ftyp")
        .map_or(&[], super::value::Atom::raw)
}
