use super::{error::ArpError, value::ArpPacket};
pub fn write(p: &ArpPacket) -> Result<Vec<u8>, ArpError> {
    if p.hardware_type == 0 || p.protocol_type == 0 {
        return Err(ArpError::InvalidLength);
    }
    let mut o = Vec::with_capacity(28);
    o.extend_from_slice(&p.hardware_type.to_be_bytes());
    o.extend_from_slice(&p.protocol_type.to_be_bytes());
    o.extend_from_slice(&[6, 4]);
    o.extend_from_slice(&p.operation.to_be_bytes());
    o.extend_from_slice(&p.sender_hardware);
    o.extend_from_slice(&p.sender_protocol);
    o.extend_from_slice(&p.target_hardware);
    o.extend_from_slice(&p.target_protocol);
    Ok(o)
}
