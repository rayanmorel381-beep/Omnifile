mod ascii;
mod deflate;
mod predictor;
use crate::core::omni::compression::decompress::rle::unpack_runs;

use std::borrow::Cow;

use super::parser::syntax::Value;

const MAX_DECODED_STREAM: usize = 16 * 1024 * 1024;

pub(super) fn decode<'a>(dict: &Value, data: &'a [u8]) -> Option<Cow<'a, [u8]>> {
    if data.len() > MAX_DECODED_STREAM {
        return None;
    }
    let Some(filter) = dict.get(b"Filter") else {
        return Some(Cow::Borrowed(data));
    };
    let filters = match filter {
        Value::Array(filters) => filters.as_slice(),
        _ => std::slice::from_ref(filter),
    };
    if filters.len() > 8 {
        return None;
    }
    let mut decoded = Cow::Borrowed(data);
    for (i, filter) in filters.iter().enumerate() {
        let params = match dict.get(b"DecodeParms") {
            Some(Value::Array(items)) => items.get(i),
            params if filters.len() == 1 => params,
            _ => None,
        };
        let next = match filter.name()? {
            b"ASCIIHexDecode" | b"AHx" => ascii::decode_ascii_hex_stream(&decoded)?,
            b"ASCII85Decode" | b"A85" => ascii::decode_ascii85_stream(&decoded)?,
            b"RunLengthDecode" | b"RL" => unpack_runs(&decoded, MAX_DECODED_STREAM)?,
            b"FlateDecode" | b"Fl" => {
                predictor::undo(deflate::decode_flate_stream(&decoded)?, params)?
            }
            _ => return None,
        };
        if next.len() > MAX_DECODED_STREAM {
            return None;
        }
        decoded = Cow::Owned(next);
    }
    Some(decoded)
}
