use std::io::{Read, Write};

use crate::api::{ConvertError, Format, OmniValue, parse, render, strict_validate};

pub trait OmniSerialize {
    fn to_omni_value(&self) -> Result<OmniValue, ConvertError>;
}

pub trait OmniDeserialize: Sized {
    fn from_omni_value(value: &OmniValue) -> Result<Self, ConvertError>;
}

pub fn parse_typed<T: OmniDeserialize>(format: Format, input: &str) -> Result<T, ConvertError> {
    typed_format(format)?;
    strict_validate(format, input)?;
    let value = parse(format, input)?;
    T::from_omni_value(&value)
}

pub fn serialize_typed<T: OmniSerialize + ?Sized>(
    format: Format,
    value: &T,
) -> Result<String, ConvertError> {
    typed_format(format)?;
    let value = value.to_omni_value()?;
    if matches!(format, Format::Toml) && contains_null(&value) {
        return Err(ConvertError::structure(
            "TOML has no null value; omit optional fields or choose a null-capable format",
        ));
    }
    render(format, &value)
}

fn contains_null(value: &OmniValue) -> bool {
    match value {
        OmniValue::Null => true,
        OmniValue::Array(items) => items.iter().any(contains_null),
        OmniValue::Map(fields) => fields.iter().any(|(_, value)| contains_null(value)),
        OmniValue::Table { rows, .. } => rows.iter().flatten().any(contains_null),
        _ => false,
    }
}

fn typed_format(format: Format) -> Result<(), ConvertError> {
    if matches!(format, Format::Json | Format::Toml) {
        Ok(())
    } else {
        Err(ConvertError::structure(
            "typed codecs support JSON and TOML; use parse/render for other format conversions",
        ))
    }
}

pub fn parse_typed_bytes<T: OmniDeserialize>(
    format: Format,
    input: &[u8],
) -> Result<T, ConvertError> {
    let text = std::str::from_utf8(input).map_err(|e| ConvertError::parse(e.to_string()))?;
    parse_typed(format, text)
}

pub fn parse_typed_reader<T: OmniDeserialize, R: Read>(
    format: Format,
    reader: R,
    max_bytes: usize,
) -> Result<T, ConvertError> {
    let mut bytes = Vec::new();
    reader
        .take((max_bytes as u64).saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() > max_bytes {
        return Err(ConvertError::structure("typed input exceeds byte limit"));
    }
    parse_typed_bytes(format, &bytes)
}

pub fn serialize_typed_writer<T: OmniSerialize + ?Sized, W: Write>(
    format: Format,
    value: &T,
    mut writer: W,
) -> Result<(), ConvertError> {
    writer.write_all(serialize_typed(format, value)?.as_bytes())?;
    Ok(())
}
