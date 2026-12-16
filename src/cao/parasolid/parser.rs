use super::ParasolidDocument;
use crate::core::omni::errors::{ExchangeError, ExchangeResult};

pub fn read(input: &[u8]) -> ExchangeResult<ParasolidDocument> {
    if input.is_empty() {
        return Err(ExchangeError::Invalid("empty Parasolid document"));
    }
    Ok(ParasolidDocument {
        bytes: input.to_vec(),
    })
}
