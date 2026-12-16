use super::BrepDocument;
use crate::core::omni::errors::ExchangeResult;

pub fn write(document: &BrepDocument) -> ExchangeResult<Vec<u8>> {
    Ok(document.as_bytes().to_vec())
}
