use super::{error::IcmpError, value::IcmpMessage};
pub fn parse(b: &[u8]) -> Result<IcmpMessage, IcmpError> {
    if b.len() < 8 {
        return Err(IcmpError::Truncated);
    }
    let mut sum = 0u32;
    for c in b.chunks(2) {
        sum += u16::from_be_bytes([c[0], *c.get(1).unwrap_or(&0)]) as u32
    }
    while sum >> 16 != 0 {
        sum = (sum & 65535) + (sum >> 16)
    }
    if sum != 65535 {
        return Err(IcmpError::InvalidChecksum);
    }
    Ok(IcmpMessage {
        message_type: b[0],
        code: b[1],
        rest_of_header: u32::from_be_bytes([b[4], b[5], b[6], b[7]]),
        payload: b[8..].to_vec(),
    })
}
