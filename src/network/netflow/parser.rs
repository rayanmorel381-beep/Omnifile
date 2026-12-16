#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub src_addr: [u8; 4],
    pub dst_addr: [u8; 4],
    pub packets: u32,
    pub octets: u32,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export {
    pub sys_uptime: u32,
    pub unix_seconds: u32,
    pub records: Vec<Record>,
}
pub fn parse(b: &[u8]) -> Result<Export, String> {
    if b.len() < 24 || u16::from_be_bytes([b[0], b[1]]) != 5 {
        return Err("invalid NetFlow v5 header".into());
    }
    let n = u16::from_be_bytes([b[2], b[3]]) as usize;
    if n > 30 || b.len() < 24 + n * 48 {
        return Err("truncated NetFlow records".into());
    }
    let mut r = Vec::new();
    for i in 0..n {
        let p = 24 + i * 48;
        r.push(Record {
            src_addr: b[p..p + 4].try_into().unwrap(),
            dst_addr: b[p + 4..p + 8].try_into().unwrap(),
            packets: u32::from_be_bytes(b[p + 16..p + 20].try_into().unwrap()),
            octets: u32::from_be_bytes(b[p + 20..p + 24].try_into().unwrap()),
        })
    }
    Ok(Export {
        sys_uptime: u32::from_be_bytes(b[8..12].try_into().unwrap()),
        unix_seconds: u32::from_be_bytes(b[12..16].try_into().unwrap()),
        records: r,
    })
}

pub fn write(e: &Export) -> Result<Vec<u8>, String> {
    if e.records.len() > 30 {
        return Err("NetFlow v5 supports at most 30 records".into());
    }
    let mut o = vec![0u8; 24 + e.records.len() * 48];
    o[0..2].copy_from_slice(&5u16.to_be_bytes());
    o[2..4].copy_from_slice(&(e.records.len() as u16).to_be_bytes());
    o[8..12].copy_from_slice(&e.sys_uptime.to_be_bytes());
    o[12..16].copy_from_slice(&e.unix_seconds.to_be_bytes());
    for (i, r) in e.records.iter().enumerate() {
        let p = 24 + i * 48;
        o[p..p + 4].copy_from_slice(&r.src_addr);
        o[p + 4..p + 8].copy_from_slice(&r.dst_addr);
        o[p + 16..p + 20].copy_from_slice(&r.packets.to_be_bytes());
        o[p + 20..p + 24].copy_from_slice(&r.octets.to_be_bytes());
    }
    Ok(o)
}
