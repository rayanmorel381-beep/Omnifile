use super::GltfDocument;
use crate::core::omni::errors::ExchangeResult;

/// Re-emits the native container unchanged.
pub fn write(document: &GltfDocument) -> ExchangeResult<Vec<u8>> {
    Ok(document.as_bytes().to_vec())
}
