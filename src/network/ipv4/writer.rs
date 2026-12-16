use super::{error::Ipv4Error, value::Ipv4Packet};
pub fn write(p: &Ipv4Packet) -> Result<Vec<u8>, Ipv4Error> {
    if !p.options.len().is_multiple_of(4) || p.options.len() > 40 {
        return Err(Ipv4Error::InvalidHeaderLength);
    }
    let total = 20 + p.options.len() + p.payload.len();
    if total > u16::MAX as usize {
        return Err(Ipv4Error::InvalidTotalLength);
    }
    let mut o = vec![0u8; total];
    o[0] = 0x40 | (5 + p.options.len() / 4) as u8;
    o[1] = p.dscp_ecn;
    o[2..4].copy_from_slice(&(total as u16).to_be_bytes());
    o[4..6].copy_from_slice(&p.identification.to_be_bytes());
    o[6..8].copy_from_slice(&p.flags_fragment.to_be_bytes());
    o[8] = p.ttl;
    o[9] = p.protocol;
    o[12..16].copy_from_slice(&p.source);
    o[16..20].copy_from_slice(&p.destination);
    o[20..20 + p.options.len()].copy_from_slice(&p.options);
    o[20 + p.options.len()..].copy_from_slice(&p.payload);
    let mut sum = 0u32;
    for c in o[..20 + p.options.len()].chunks_exact(2) {
        sum += u16::from_be_bytes([c[0], c[1]]) as u32
    }
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16)
    }
    o[10..12].copy_from_slice((!sum as u16).to_be_bytes().as_ref());
    Ok(o)
}
