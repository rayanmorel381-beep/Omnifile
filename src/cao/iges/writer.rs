use super::IgesDocument;
use crate::core::omni::errors::ExchangeResult;

pub fn write(document: &IgesDocument) -> ExchangeResult<Vec<u8>> {
    Ok(document.as_bytes().to_vec())
}
