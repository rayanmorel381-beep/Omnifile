use super::{error::Ipv6Error, value::Ipv6Packet};
pub fn parse(b: &[u8]) -> Result<Ipv6Packet, Ipv6Error> {
    if b.len() < 40 {
        return Err(Ipv6Error::Truncated);
    }
    if b[0] >> 4 != 6 {
        return Err(Ipv6Error::InvalidVersion);
    }
    let plen = u16::from_be_bytes([b[4], b[5]]) as usize;
    if b.len() < 40 + plen {
        return Err(Ipv6Error::InvalidPayloadLength);
    }
    Ok(Ipv6Packet {
        traffic_class: ((b[0] & 15) << 4) | (b[1] >> 4),
        flow_label: ((u32::from(b[1] & 15)) << 16) | u32::from(u16::from_be_bytes([b[2], b[3]])),
        next_header: b[6],
        hop_limit: b[7],
        source: b[8..24].try_into().unwrap(),
        destination: b[24..40].try_into().unwrap(),
        payload: b[40..40 + plen].to_vec(),
    })
}
