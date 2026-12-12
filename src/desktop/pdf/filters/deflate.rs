use super::MAX_DECODED_STREAM;

pub(super) fn decode_flate_stream(bytes: &[u8]) -> Option<Vec<u8>> {
    crate::core::omni::compression::decompress::deflate::inflate_zlib(bytes, MAX_DECODED_STREAM)
}
