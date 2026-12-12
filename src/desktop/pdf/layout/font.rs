use super::widths;
use crate::desktop::pdf::encoding::encode_win_ansi;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::desktop::pdf) enum Face {
    Regular,
    Bold,
    Italic,
    Mono,
    Symbol,
}

pub(in crate::desktop::pdf) const SYMBOLS: [char; 19] = [
    '→', '←', '↑', '↓', '↔', '✓', '✔', '✗', '─', '│', '├', '└', '┌', '┤', '┘', '┐', '┬', '┴', '┼',
];
pub(in crate::desktop::pdf) const SYMBOL_WIDTH: u16 = 600;

pub(in crate::desktop::pdf) fn symbol_code(ch: char) -> Option<u8> {
    SYMBOLS
        .iter()
        .position(|&symbol| symbol == ch)
        .map(|i| (i + 1) as u8)
}

pub(super) fn width(ch: char, face: Face, size: f32) -> f32 {
    if matches!(face, Face::Mono | Face::Symbol) || encode_win_ansi(ch).is_none() {
        return size * (f32::from(SYMBOL_WIDTH) / 1000.0);
    }
    size * widths::units(encode_win_ansi(ch).unwrap_or(b'?'), face == Face::Bold)
}
