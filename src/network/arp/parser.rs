use super::{error::ArpError, value::ArpPacket};
pub fn parse(input: &[u8]) -> Result<ArpPacket, ArpError> {
    if input.len() < 28 {
        return Err(ArpError::Truncated);
    }
    let hardware_type = u16::from_be_bytes([input[0], input[1]]);
    let protocol_type = u16::from_be_bytes([input[2], input[3]]);
    let hlen = input[4];
    let plen = input[5];
    if hlen != 6 {
        return Err(ArpError::InvalidHardware);
    }
    if plen != 4 {
        return Err(ArpError::InvalidProtocol);
    }
    let operation = u16::from_be_bytes([input[6], input[7]]);
    Ok(ArpPacket {
        hardware_type,
        protocol_type,
        operation,
        sender_hardware: input[8..14].try_into().unwrap(),
        sender_protocol: input[14..18].try_into().unwrap(),
        target_hardware: input[18..24].try_into().unwrap(),
        target_protocol: input[24..28].try_into().unwrap(),
    })
}
