use super::ParasolidDocument;
use crate::core::omni::errors::ExchangeResult;

pub fn write(document: &ParasolidDocument) -> ExchangeResult<Vec<u8>> {
    Ok(document.as_bytes().to_vec())
}
