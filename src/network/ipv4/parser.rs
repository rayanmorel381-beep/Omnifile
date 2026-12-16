use super::{error::Ipv4Error, value::Ipv4Packet};
pub fn parse(input: &[u8]) -> Result<Ipv4Packet, Ipv4Error> {
    if input.len() < 20 {
        return Err(Ipv4Error::Truncated);
    }
    let vihl = input[0];
    if vihl >> 4 != 4 {
        return Err(Ipv4Error::InvalidVersion);
    }
    let h = (vihl & 15) as usize * 4;
    if !(20..=60).contains(&h) || input.len() < h {
        return Err(Ipv4Error::InvalidHeaderLength);
    }
    let total = u16::from_be_bytes([input[2], input[3]]) as usize;
    if total < h || total > input.len() {
        return Err(Ipv4Error::InvalidTotalLength);
    }
    let mut sum = 0u32;
    for c in input[..h].chunks_exact(2) {
        sum += u16::from_be_bytes([c[0], c[1]]) as u32
    }
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16)
    }
    if sum != 0xffff {
        return Err(Ipv4Error::InvalidChecksum);
    }
    Ok(Ipv4Packet {
        dscp_ecn: input[1],
        identification: u16::from_be_bytes([input[4], input[5]]),
        flags_fragment: u16::from_be_bytes([input[6], input[7]]),
        ttl: input[8],
        protocol: input[9],
        source: input[12..16].try_into().unwrap(),
        destination: input[16..20].try_into().unwrap(),
        options: input[20..h].to_vec(),
        payload: input[h..total].to_vec(),
    })
}
