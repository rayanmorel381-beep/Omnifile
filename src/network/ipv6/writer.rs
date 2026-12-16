use super::{error::Ipv6Error, value::Ipv6Packet};
pub fn write(p: &Ipv6Packet) -> Result<Vec<u8>, Ipv6Error> {
    if p.payload.len() > u16::MAX as usize {
        return Err(Ipv6Error::InvalidPayloadLength);
    }
    let mut b = vec![0; 40 + p.payload.len()];
    b[0] = 0x60 | (p.traffic_class >> 4);
    b[1] = (p.traffic_class << 4) | ((p.flow_label >> 16) as u8 & 15);
    b[2..4].copy_from_slice(&(p.flow_label as u16).to_be_bytes());
    b[4..6].copy_from_slice(&(p.payload.len() as u16).to_be_bytes());
    b[6] = p.next_header;
    b[7] = p.hop_limit;
    b[8..24].copy_from_slice(&p.source);
    b[24..40].copy_from_slice(&p.destination);
    b[40..].copy_from_slice(&p.payload);
    Ok(b)
}
