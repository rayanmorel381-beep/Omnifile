//! Format-neutral output plumbing.
//!
//! This module writes bytes produced by the Omni codec to arbitrary sinks.
//! It deliberately contains no format encoding rules.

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

pub(crate) fn write_converted<W: Write>(
    from: Format,
    to: Format,
    input: &[u8],
    writer: &mut W,
) -> Result<(), ConvertError> {
    let bytes = parser::convert(from, to, input)?;
    write_all(writer, &bytes)
}
