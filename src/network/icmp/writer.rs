use super::{error::IcmpError, value::IcmpMessage};

pub fn write(message: &IcmpMessage) -> Result<Vec<u8>, IcmpError> {
    let mut bytes = Vec::with_capacity(8 + message.payload.len());
    bytes.extend_from_slice(&[message.message_type, message.code, 0, 0]);
    bytes.extend_from_slice(&message.rest_of_header.to_be_bytes());
    bytes.extend_from_slice(&message.payload);

    let mut sum = 0u32;
    for chunk in bytes.chunks(2) {
        let word = u16::from_be_bytes([chunk[0], *chunk.get(1).unwrap_or(&0)]);
        sum += u32::from(word);
    }
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    bytes[2..4].copy_from_slice(&(!sum as u16).to_be_bytes());
    Ok(bytes)
}
