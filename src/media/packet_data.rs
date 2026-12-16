use crate::core::omni::{
    errors::ConvertError,
    value::{OmniValue as V, field},
};

pub(super) fn object<const N: usize>(entries: [(&str, V); N]) -> V {
    V::Map(
        entries
            .into_iter()
            .map(|(key, value)| (key.into(), value))
            .collect(),
    )
}

pub(super) fn get<'a>(value: &'a V, key: &str) -> Result<&'a V, ConvertError> {
    field(value, key).ok_or_else(|| ConvertError::structure(format!("missing media field {key}")))
}

pub(super) fn text(value: &V) -> Result<&str, ConvertError> {
    value
        .as_str()
        .ok_or_else(|| ConvertError::structure("expected media text"))
}

pub(super) fn array(value: &V) -> Result<&[V], ConvertError> {
    value
        .as_array()
        .ok_or_else(|| ConvertError::structure("expected media array"))
}

#[cfg(feature = "ogg")]
pub(super) fn integer(value: &V) -> Result<i64, ConvertError> {
    value
        .as_integer()
        .ok_or_else(|| ConvertError::structure("expected media integer"))
}

pub(super) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(DIGITS[usize::from(byte >> 4)] as char);
        out.push(DIGITS[usize::from(byte & 15)] as char);
    }
    out
}

pub(super) fn bytes(value: &V, cap: usize) -> Result<Vec<u8>, ConvertError> {
    let source = text(value)?.as_bytes();
    if source.len() % 2 != 0 || source.len() / 2 > cap {
        return Err(ConvertError::structure("invalid media hex length"));
    }
    source
        .chunks_exact(2)
        .map(|p| {
            let digit = |n: u8| {
                (n as char)
                    .to_digit(16)
                    .map(|n| n as u8)
                    .ok_or_else(|| ConvertError::structure("invalid media hex digit"))
            };
            Ok((digit(p[0])? << 4) | digit(p[1])?)
        })
        .collect()
}
