#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsMessage {
    pub id: u16,
    pub flags: u16,
    pub questions: Vec<DnsQuestion>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsQuestion {
    pub name: String,
    pub qtype: u16,
    pub qclass: u16,
}
fn name(bytes: &[u8], mut p: usize) -> Result<(String, usize), String> {
    let mut labels = Vec::new();
    loop {
        let n = *bytes.get(p).ok_or("truncated DNS name")? as usize;
        p += 1;
        if n == 0 {
            break;
        }
        if n > 63 || p + n > bytes.len() {
            return Err("invalid DNS label".into());
        }
        labels.push(
            std::str::from_utf8(&bytes[p..p + n])
                .map_err(|_| "non UTF-8 DNS label")?
                .to_owned(),
        );
        p += n
    }
    Ok((labels.join("."), p))
}
pub fn parse(input: &[u8]) -> Result<DnsMessage, String> {
    if input.len() < 12 {
        return Err("truncated DNS header".into());
    }
    let id = u16::from_be_bytes([input[0], input[1]]);
    let flags = u16::from_be_bytes([input[2], input[3]]);
    let n = u16::from_be_bytes([input[4], input[5]]) as usize;
    let mut p = 12;
    let mut questions = Vec::with_capacity(n);
    for _ in 0..n {
        let (name, np) = name(input, p)?;
        p = np;
        if p + 4 > input.len() {
            return Err("truncated DNS question".into());
        }
        questions.push(DnsQuestion {
            name,
            qtype: u16::from_be_bytes([input[p], input[p + 1]]),
            qclass: u16::from_be_bytes([input[p + 2], input[p + 3]]),
        });
        p += 4
    }
    Ok(DnsMessage {
        id,
        flags,
        questions,
    })
}
pub fn write(m: &DnsMessage) -> Result<Vec<u8>, String> {
    let mut o = Vec::new();
    o.extend_from_slice(&m.id.to_be_bytes());
    o.extend_from_slice(&m.flags.to_be_bytes());
    o.extend_from_slice(&(m.questions.len() as u16).to_be_bytes());
    o.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    for q in &m.questions {
        for l in q.name.split('.') {
            if l.len() > 63 {
                return Err("DNS label too long".into());
            }
            o.push(l.len() as u8);
            o.extend_from_slice(l.as_bytes())
        }
        o.push(0);
        o.extend_from_slice(&q.qtype.to_be_bytes());
        o.extend_from_slice(&q.qclass.to_be_bytes())
    }
    Ok(o)
}
