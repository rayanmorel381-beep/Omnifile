#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub fin: bool,
    pub opcode: u8,
    pub masked: bool,
    pub payload: Vec<u8>,
}
pub fn parse(input: &[u8]) -> Result<Frame, String> {
    if input.len() < 2 {
        return Err("truncated WebSocket frame".into());
    }
    let fin = input[0] & 0x80 != 0;
    let opcode = input[0] & 0x0f;
    let masked = input[1] & 0x80 != 0;
    let mut n = (input[1] & 0x7f) as usize;
    let mut p = 2;
    if n == 126 {
        if input.len() < 4 {
            return Err("truncated WebSocket length".into());
        }
        n = u16::from_be_bytes([input[2], input[3]]) as usize;
        p = 4
    } else if n == 127 {
        if input.len() < 10 {
            return Err("truncated WebSocket length".into());
        }
        n = u64::from_be_bytes(input[2..10].try_into().unwrap())
            .try_into()
            .map_err(|_| "WebSocket frame too large")?;
        p = 10
    }
    let key = if masked {
        if input.len() < p + 4 {
            return Err("truncated WebSocket mask".into());
        }
        let k = [input[p], input[p + 1], input[p + 2], input[p + 3]];
        p += 4;
        Some(k)
    } else {
        None
    };
    if input.len() < p + n {
        return Err("truncated WebSocket payload".into());
    }
    let mut payload = input[p..p + n].to_vec();
    if let Some(k) = key {
        for (i, b) in payload.iter_mut().enumerate() {
            *b ^= k[i % 4]
        }
    }
    Ok(Frame {
        fin,
        opcode,
        masked,
        payload,
    })
}
pub fn write(f: &Frame) -> Vec<u8> {
    let mut o = vec![(f.fin as u8) << 7 | (f.opcode & 15)];
    let n = f.payload.len();
    let mask = f.masked;
    o.push(
        (if mask { 0x80 } else { 0 })
            | if n < 126 {
                n as u8
            } else if n <= u16::MAX as usize {
                126
            } else {
                127
            },
    );
    if n >= 126 && n <= u16::MAX as usize {
        o.extend_from_slice(&(n as u16).to_be_bytes())
    } else if n > u16::MAX as usize {
        o.extend_from_slice(&(n as u64).to_be_bytes())
    }
    let key = [0u8; 4];
    if mask {
        o.extend_from_slice(&key)
    }
    for (i, b) in f.payload.iter().enumerate() {
        o.push(if mask { *b ^ key[i % 4] } else { *b })
    }
    o
}
