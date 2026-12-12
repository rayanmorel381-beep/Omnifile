use super::ThreeMfDocument;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};
use crate::desktop::zip::ZipArchive;

/// Opens the native package without decoding its geometry.
pub fn read(input: &[u8]) -> ExchangeResult<ThreeMfDocument> {
    let archive =
        ZipArchive::open(input).map_err(|_| ExchangeError::Invalid("invalid 3MF ZIP package"))?;
    if !archive
        .entries()
        .iter()
        .any(|entry| entry.name == "[Content_Types].xml")
    {
        return Err(ExchangeError::Invalid("missing 3MF package content types"));
    }
    Ok(ThreeMfDocument {
        bytes: input.to_vec(),
    })
}
