use super::FbxDocument;
use crate::core::omni::errors::ExchangeResult;

pub fn write(document: &FbxDocument) -> ExchangeResult<Vec<u8>> {
    Ok(document.as_bytes().to_vec())
}
