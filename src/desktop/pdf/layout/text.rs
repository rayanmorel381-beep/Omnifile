use super::font::symbol_code;
use crate::desktop::pdf::encoding::encode_win_ansi;

const COLUMNS: usize = 68;
pub(in crate::desktop::pdf) const ROWS_PER_PAGE: usize = 47;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::desktop::pdf) enum TextFace {
    Text,
    Symbols,
}

pub(in crate::desktop::pdf) fn plain_lines(text: &str, strict: bool) -> Result<Vec<Vec<u8>>, char> {
    wrap_lines(text, b' ', |ch| {
        encode_win_ansi(ch).or((!strict).then_some(b'?')).ok_or(ch)
    })
}

pub(in crate::desktop::pdf) fn symbol_lines(text: &str) -> Result<Vec<Vec<(TextFace, u8)>>, char> {
    wrap_lines(text, (TextFace::Text, b' '), |ch| {
        encode_win_ansi(ch)
            .map(|code| (TextFace::Text, code))
            .or_else(|| symbol_code(ch).map(|code| (TextFace::Symbols, code)))
            .ok_or(ch)
    })
}

fn wrap_lines<T: Copy>(
    text: &str,
    space: T,
    encode: impl Fn(char) -> Result<T, char>,
) -> Result<Vec<Vec<T>>, char> {
    let mut lines = Vec::new();
    for row in text.split('\n') {
        let mut bytes = Vec::new();
        for ch in row.trim_end_matches('\r').chars() {
            if ch == '\t' {
                bytes.resize(bytes.len() + (4 - bytes.len() % 4), space);
            } else {
                bytes.push(encode(ch)?);
            }
        }
        if bytes.is_empty() {
            lines.push(Vec::new());
        } else {
            lines.extend(bytes.chunks(COLUMNS).map(<[T]>::to_vec));
        }
    }
    Ok(lines)
}
