use super::{errors::ConvertError, format::Format, parser, value::OmniValue};
use std::io::Write;
use std::path::Path;

pub(crate) fn write_all<W: Write>(writer: &mut W, bytes: &[u8]) -> Result<(), ConvertError> {
    writer
        .write_all(bytes)
        .map_err(|error| ConvertError::parse(error.to_string()))
}

pub(crate) fn write_value<W: Write>(
    format: Format,
    value: &OmniValue,
    writer: &mut W,
) -> Result<(), ConvertError> {
    let bytes = parser::format_bytes(format, value)?;
    write_all(writer, &bytes)
}

pub(crate) fn write_file(
    format: Format,
    value: &OmniValue,
    path: &Path,
) -> Result<(), ConvertError> {
    let bytes = parser::format_bytes(format, value)?;
    std::fs::write(path, bytes).map_err(|error| ConvertError::parse(error.to_string()))
}

#[cfg(omni_code)]
pub(super) fn write_code(format: Format, value: &OmniValue) -> Result<String, ConvertError> {
    use super::{sitter::parser, value::field};

    let source = if let Some(text) = value.as_str() {
        text
    } else {
        let language = field(value, "language").and_then(OmniValue::as_str);
        if language != Some(format.as_str()) {
            return Err(ConvertError::structure(
                "expected a source document for the requested language; transpilation is not supported",
            ));
        }
        field(value, "source")
            .and_then(OmniValue::as_str)
            .ok_or_else(|| ConvertError::structure("missing source text"))?
    };
    parser::validate(format, source.as_bytes())?;
    Ok(source.to_owned())
}
