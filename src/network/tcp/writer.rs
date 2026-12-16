use super::{error::TcpError, value::TcpSegment};

pub fn write(segment: &TcpSegment) -> Result<Vec<u8>, TcpError> {
    if segment.options.len() > 40 || !segment.options.len().is_multiple_of(4) {
        return Err(TcpError::InvalidHeaderLength);
    }
    let header_len = 20 + segment.options.len();
    let mut out = Vec::with_capacity(header_len + segment.payload.len());
    out.extend_from_slice(&segment.source_port.to_be_bytes());
    out.extend_from_slice(&segment.destination_port.to_be_bytes());
    out.extend_from_slice(&segment.sequence_number.to_be_bytes());
    out.extend_from_slice(&segment.acknowledgement_number.to_be_bytes());
    out.push(((header_len / 4) as u8) << 4 | ((segment.flags >> 8) as u8 & 0x0f));
    out.push(segment.flags as u8);
    out.extend_from_slice(&segment.window_size.to_be_bytes());
    out.extend_from_slice(&segment.checksum.unwrap_or(0).to_be_bytes());
    out.extend_from_slice(&segment.urgent_pointer.to_be_bytes());
    out.extend_from_slice(&segment.options);
    out.extend_from_slice(&segment.payload);
    Ok(out)
}
