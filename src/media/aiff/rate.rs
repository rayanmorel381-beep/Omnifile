use super::value::bad;
use crate::api::ConvertError;

pub(super) fn decode(bytes: &[u8]) -> Result<u32, ConvertError> {
    let exp = u16::from_be_bytes(bytes[..2].try_into().unwrap());
    let mantissa = u64::from_be_bytes(bytes[2..10].try_into().unwrap());
    if !(16383..=16414).contains(&exp) || mantissa >> 63 != 1 {
        return Err(bad("invalid or out-of-range extended sample rate"));
    }
    let shift = 63 - (exp - 16383);
    if mantissa & ((1u64 << shift) - 1) != 0 {
        return Err(bad("fractional sample rates are not supported"));
    }
    Ok((mantissa >> shift) as u32)
}

pub(super) fn encode(rate: u32) -> [u8; 10] {
    debug_assert_ne!(rate, 0);
    let exp = 31 - rate.leading_zeros();
    let mut out = [0; 10];
    out[..2].copy_from_slice(&(16383 + exp as u16).to_be_bytes());
    out[2..].copy_from_slice(&(u64::from(rate) << (63 - exp)).to_be_bytes());
    out
}
