use super::BrepDocument;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};

pub fn read(input: &[u8]) -> ExchangeResult<BrepDocument> {
    if input.is_empty() {
        return Err(ExchangeError::Invalid("empty BREP document"));
    }
    Ok(BrepDocument {
        bytes: input.to_vec(),
    })
}
