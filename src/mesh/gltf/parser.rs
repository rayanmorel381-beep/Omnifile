use super::GltfDocument;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};

/// Opens the native container without decoding its geometry.
pub fn read(input: &[u8]) -> ExchangeResult<GltfDocument> {
    let s = std::str::from_utf8(input).map_err(|_| ExchangeError::Utf8)?;
    if !s.contains("\"asset\"") || !s.contains("\"version\"") {
        return Err(ExchangeError::Invalid("invalid glTF JSON document"));
    }
    Ok(GltfDocument {
        bytes: input.to_vec(),
    })
}
