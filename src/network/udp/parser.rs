use super::{error::UdpError, value::UdpDatagram};

pub fn parse(input: &[u8]) -> Result<UdpDatagram, UdpError> {
    if input.len() < 8 {
        return Err(UdpError::Truncated);
    }
    let length = usize::from(u16::from_be_bytes([input[4], input[5]]));
    if length < 8 || length > input.len() {
        return Err(UdpError::InvalidLength);
    }
    let checksum = u16::from_be_bytes([input[6], input[7]]);
    Ok(UdpDatagram {
        source_port: u16::from_be_bytes([input[0], input[1]]),
        destination_port: u16::from_be_bytes([input[2], input[3]]),
        payload: input[8..length].to_vec(),
        checksum: (checksum != 0).then_some(checksum),
    })
}
