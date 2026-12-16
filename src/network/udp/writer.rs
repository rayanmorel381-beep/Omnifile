use super::{error::UdpError, value::UdpDatagram};

pub fn write(datagram: &UdpDatagram) -> Result<Vec<u8>, UdpError> {
    let length = 8usize
        .checked_add(datagram.payload.len())
        .ok_or(UdpError::InvalidLength)?;
    if length > usize::from(u16::MAX) {
        return Err(UdpError::InvalidLength);
    }
    let mut out = Vec::with_capacity(length);
    out.extend_from_slice(&datagram.source_port.to_be_bytes());
    out.extend_from_slice(&datagram.destination_port.to_be_bytes());
    out.extend_from_slice(&(length as u16).to_be_bytes());
    out.extend_from_slice(&datagram.checksum.unwrap_or(0).to_be_bytes());
    out.extend_from_slice(&datagram.payload);
    Ok(out)
}
