use super::{error::TcpError, value::TcpSegment};

pub fn parse(input: &[u8]) -> Result<TcpSegment, TcpError> {
    if input.len() < 20 {
        return Err(TcpError::Truncated);
    }
    let data_offset = usize::from(input[12] >> 4) * 4;
    if !(20..=60).contains(&data_offset) || data_offset > input.len() {
        return Err(TcpError::InvalidHeaderLength);
    }
    let checksum = u16::from_be_bytes([input[16], input[17]]);
    Ok(TcpSegment {
        source_port: u16::from_be_bytes([input[0], input[1]]),
        destination_port: u16::from_be_bytes([input[2], input[3]]),
        sequence_number: u32::from_be_bytes(input[4..8].try_into().unwrap()),
        acknowledgement_number: u32::from_be_bytes(input[8..12].try_into().unwrap()),
        flags: u16::from_be_bytes([input[12] & 0x0f, input[13]]),
        window_size: u16::from_be_bytes([input[14], input[15]]),
        urgent_pointer: u16::from_be_bytes([input[18], input[19]]),
        options: input[20..data_offset].to_vec(),
        payload: input[data_offset..].to_vec(),
        checksum: (checksum != 0).then_some(checksum),
    })
}
