const WIN_ANSI: [char; 32] = [
    '€', '\u{fffd}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{fffd}', 'Ž',
    '\u{fffd}', '\u{fffd}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{fffd}',
    'ž', 'Ÿ',
];

pub(super) fn encode_win_ansi(c: char) -> Option<u8> {
    match c {
        ' '..='~' | '\u{00a0}'..='\u{00ff}' => Some(c as u8),
        '\u{fffd}' => None,
        _ => WIN_ANSI
            .iter()
            .position(|&candidate| candidate == c)
            .map(|i| i as u8 + 0x80),
    }
}

pub(crate) fn decode_win_ansi(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&byte| match byte {
            0x80..=0x9f => WIN_ANSI[usize::from(byte - 0x80)],
            _ => char::from(byte),
        })
        .collect()
}
