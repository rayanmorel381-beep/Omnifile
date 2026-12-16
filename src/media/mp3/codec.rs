use super::{parser, writer};
use crate::core::omni::errors::ExchangeResult;

pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    writer::write(&parser::read(input)?)
}

pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    writer::write(&parser::read(input)?)
}
