#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packet {
    pub interface_id: u32,
    pub timestamp: u64,
    pub data: Vec<u8>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capture {
    pub packets: Vec<Packet>,
}
pub fn parse(b: &[u8]) -> Result<Capture, String> {
    if b.len() < 28 || &b[..4] != b"\x0a\x0d\x0d\x0a" {
        return Err("invalid PCAPNG section".into());
    }
    let mut p = 28;
    let mut out = Vec::new();
    while p + 12 <= b.len() {
        let t = u32::from_le_bytes(b[p..p + 4].try_into().unwrap());
        let n = u32::from_le_bytes(b[p + 4..p + 8].try_into().unwrap()) as usize;
        if n < 12 || p + n > b.len() {
            return Err("invalid PCAPNG block length".into());
        }
        if t == 6 && n >= 32 {
            let cap = u32::from_le_bytes(b[p + 20..p + 24].try_into().unwrap()) as usize;
            let end = (p + 28 + cap).min(p + n - 4);
            out.push(Packet {
                interface_id: u32::from_le_bytes(b[p + 8..p + 12].try_into().unwrap()),
                timestamp: ((u32::from_le_bytes(b[p + 12..p + 16].try_into().unwrap()) as u64)
                    << 32)
                    | u32::from_le_bytes(b[p + 16..p + 20].try_into().unwrap()) as u64,
                data: b[p + 28..end].to_vec(),
            })
        }
        p += n
    }
    Ok(Capture { packets: out })
}

pub fn write(c: &Capture) -> Vec<u8> {
    let mut o = Vec::new();
    o.extend_from_slice(b"\x0a\x0d\x0d\x0a");
    o.extend_from_slice(&28u32.to_le_bytes());
    o.extend_from_slice(&0x1a2b3c4du32.to_le_bytes());
    o.extend_from_slice(&0xffff_ffff_ffff_ffffu64.to_le_bytes());
    o.extend_from_slice(&28u32.to_le_bytes());
    for p in &c.packets {
        let padded = (p.data.len() + 3) & !3;
        let length = 32 + padded;
        o.extend_from_slice(&6u32.to_le_bytes());
        o.extend_from_slice(&(length as u32).to_le_bytes());
        o.extend_from_slice(&p.interface_id.to_le_bytes());
        o.extend_from_slice(&((p.timestamp >> 32) as u32).to_le_bytes());
        o.extend_from_slice(&(p.timestamp as u32).to_le_bytes());
        o.extend_from_slice(&(p.data.len() as u32).to_le_bytes());
        o.extend_from_slice(&(p.data.len() as u32).to_le_bytes());
        o.extend_from_slice(&p.data);
        o.resize(o.len() + padded - p.data.len(), 0);
        o.extend_from_slice(&(length as u32).to_le_bytes());
    }
    o
}
