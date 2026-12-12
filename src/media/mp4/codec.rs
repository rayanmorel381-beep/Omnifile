use super::{error::invalid, interchange, parser, track, writer};
use crate::api::{ConvertError, ExchangeError, ExchangeResult, OmniValue as V};

/// Validates the MP4 container and returns its normalized bytes.
pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    let atoms =
        parser::read(input).map_err(|_| ExchangeError::Invalid("invalid or unsupported MP4"))?;
    writer::write(&atoms).map_err(|_| ExchangeError::Invalid("cannot normalize MP4"))
}

/// Rebuilds an unfragmented MP4 and rebases its chunk offsets.
pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    read(input)
}

pub(crate) fn parse_omni(input: &[u8]) -> Result<V, ConvertError> {
    let atoms = parser::read(input)?;
    Ok(V::Map(vec![
        ("container".into(), V::String("mp4".into())),
        ("tracks".into(), V::Array(track::read(&atoms)?)),
        (
            "boxes".into(),
            V::Array(atoms.iter().map(interchange::encode).collect()),
        ),
    ]))
}

pub(crate) fn write_omni(value: &V) -> Result<Vec<u8>, ConvertError> {
    if !matches!(interchange::field(value, "container")?, V::String(kind) if kind == "mp4") {
        return Err(invalid("expected MP4 interchange container"));
    }
    writer::write(&interchange::decode(interchange::field(value, "boxes")?)?)
}
