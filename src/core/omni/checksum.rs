#[cfg(any(feature = "zip", feature = "png"))]
const CRC_TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = (crc >> 1) ^ if crc & 1 == 1 { 0xedb8_8320 } else { 0 };
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
};

#[cfg(any(feature = "zip", feature = "png"))]
pub(crate) fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |crc, &b| {
        (crc >> 8) ^ CRC_TABLE[(crc as u8 ^ b) as usize]
    })
}

#[cfg(any(feature = "pdf", feature = "png", feature = "tiff"))]
pub(crate) fn adler32(bytes: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65_521;
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in bytes {
        a = (a + u32::from(byte)) % MOD_ADLER;
        b = (b + a) % MOD_ADLER;
    }
    (b << 16) | a
}

#[cfg(feature = "ogg")]
pub(crate) fn ogg_crc32(page: &[u8]) -> u32 {
    const TABLE: [u32; 256] = ogg_table();
    page.iter().enumerate().fold(0u32, |crc, (i, &b)| {
        let b = if (22..26).contains(&i) { 0 } else { b };
        (crc << 8) ^ TABLE[usize::from((crc >> 24) as u8 ^ b)]
    })
}

#[cfg(feature = "ogg")]
const fn ogg_table() -> [u32; 256] {
    let mut entries = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut state = (i as u32) << 24;
        let mut j = 0;
        while j < 8 {
            state = (state << 1)
                ^ if state & (1 << 31) != 0 {
                    0x04c11db7
                } else {
                    0
                };
            j += 1;
        }
        entries[i] = state;
        i += 1;
    }
    entries
}
