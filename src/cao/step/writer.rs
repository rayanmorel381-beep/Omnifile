use super::StepDocument;
use crate::core::omni::errors::ExchangeResult;

pub fn write(document: &StepDocument) -> ExchangeResult<Vec<u8>> {
    Ok(document.as_bytes().to_vec())
}
