use super::StepDocument;
use crate::core::omni::errors::ExchangeResult;

/// Re-emits the native container unchanged.
pub fn write(document: &StepDocument) -> ExchangeResult<Vec<u8>> {
    Ok(document.as_bytes().to_vec())
}
