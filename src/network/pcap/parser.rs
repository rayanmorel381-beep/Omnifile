#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packet {
    pub timestamp_seconds: u32,
    pub timestamp_fraction: u32,
    pub data: Vec<u8>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capture {
    pub link_type: u32,
    pub snaplen: u32,
    pub packets: Vec<Packet>,
}
pub fn parse(b: &[u8]) -> Result<Capture, String> {
    if b.len() < 24 {
        return Err("truncated PCAP header".into());
    }
    let le = &b[..4] == b"\xd4\xc3\xb2\xa1";
    if !le && &b[..4] != b"\xa1\xb2\xc3\xd4" {
        return Err("invalid PCAP magic".into());
    }
    let u = |x: &[u8]| {
        if le {
            u32::from_le_bytes(x.try_into().unwrap())
        } else {
            u32::from_be_bytes(x.try_into().unwrap())
        }
    };
    let mut p = 24;
    let mut packets = Vec::new();
    while p < b.len() {
        if p + 16 > b.len() {
            return Err("truncated PCAP record".into());
        }
        let n = u(&b[p + 8..p + 12]) as usize;
        let q = Packet {
            timestamp_seconds: u(&b[p..p + 4]),
            timestamp_fraction: u(&b[p + 4..p + 8]),
            data: b
                .get(p + 16..p + 16 + n)
                .ok_or("truncated PCAP packet")?
                .to_vec(),
        };
        packets.push(q);
        p += 16 + n
    }
    Ok(Capture {
        link_type: u(&b[20..24]),
        snaplen: u(&b[16..20]),
        packets,
    })
}
pub fn write(c: &Capture) -> Vec<u8> {
    let mut o = b"\xd4\xc3\xb2\xa1\x02\x00\x04\x00\x00\x00\x00\x00\x00\x00\x00\x00".to_vec();
    o.extend_from_slice(&c.snaplen.to_le_bytes());
    o.extend_from_slice(&c.link_type.to_le_bytes());
    for p in &c.packets {
        o.extend_from_slice(&p.timestamp_seconds.to_le_bytes());
        o.extend_from_slice(&p.timestamp_fraction.to_le_bytes());
        o.extend_from_slice(&(p.data.len() as u32).to_le_bytes());
        o.extend_from_slice(&(p.data.len() as u32).to_le_bytes());
        o.extend_from_slice(&p.data)
    }
    o
}
