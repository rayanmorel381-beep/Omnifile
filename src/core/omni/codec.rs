use super::errors::ExchangeResult;

/// Common byte-oriented contract for format adapters.
pub(crate) trait ByteCodec {
    fn read(input: &[u8]) -> ExchangeResult<Vec<u8>>;
    fn write(input: &[u8]) -> ExchangeResult<Vec<u8>>;
}

pub(crate) fn read<C: ByteCodec>(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    C::read(input)
}
pub(crate) fn write<C: ByteCodec>(input: &[u8]) -> ExchangeResult<Vec<u8>> {
    C::write(input)
}
