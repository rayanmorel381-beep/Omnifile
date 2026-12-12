use super::FbxDocument;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};

/// Opens the native container without decoding its geometry.
pub fn read(input: &[u8]) -> ExchangeResult<FbxDocument> {
    if !input.starts_with(b"Kaydara FBX Binary")
        && std::str::from_utf8(input)
            .map(|s| !s.contains("FBXHeaderExtension"))
            .unwrap_or(true)
    {
        return Err(ExchangeError::Invalid("invalid FBX header"));
    }
    Ok(FbxDocument {
        bytes: input.to_vec(),
    })
}
