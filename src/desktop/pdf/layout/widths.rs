// Standard PDF Helvetica advance widths in thousandths of an em, indexed by WinAnsi byte.
const REGULAR: [u16; 224] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
    556, 556, 556, 222, 556, 333, 1000, 556, 556, 333, 1000, 667, 333, 1000, 556, 611, 556, 556,
    222, 222, 333, 333, 350, 556, 1000, 333, 1000, 500, 333, 944, 556, 500, 667, 278, 333, 556,
    556, 556, 556, 556, 556, 556, 737, 556, 556, 556, 333, 737, 556, 400, 584, 333, 333, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 556, 556, 611, 667, 667, 667, 667, 667, 667, 1000, 722, 667,
    667, 667, 667, 278, 278, 278, 278, 722, 722, 778, 778, 778, 778, 778, 584, 778, 722, 722, 722,
    722, 667, 667, 611, 556, 556, 556, 556, 556, 556, 889, 500, 556, 556, 556, 556, 222, 222, 222,
    222, 556, 556, 556, 556, 556, 556, 556, 584, 611, 556, 556, 556, 556, 500, 556, 500,
];
const BOLD: [u16; 224] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611, 975, 722, 722, 722, 722, 667,
    611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 333, 278, 333, 584, 556, 333, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556,
    278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
    556, 556, 556, 278, 556, 500, 1000, 556, 556, 333, 1000, 667, 333, 1000, 556, 611, 556, 556,
    278, 278, 500, 500, 350, 556, 1000, 333, 1000, 556, 333, 944, 556, 500, 667, 278, 333, 556,
    556, 556, 556, 556, 556, 556, 737, 556, 556, 556, 333, 737, 556, 400, 584, 333, 333, 556, 611,
    556, 556, 556, 556, 556, 556, 556, 556, 556, 611, 722, 722, 722, 722, 722, 722, 1000, 722, 667,
    667, 667, 667, 278, 278, 278, 278, 722, 722, 778, 778, 778, 778, 778, 584, 778, 722, 722, 722,
    722, 667, 667, 611, 556, 556, 556, 556, 556, 556, 889, 556, 556, 556, 556, 556, 278, 278, 278,
    278, 611, 611, 611, 611, 611, 611, 611, 584, 611, 611, 611, 611, 611, 556, 611, 556,
];

pub(super) fn units(byte: u8, bold: bool) -> f32 {
    let table = if bold { &BOLD } else { &REGULAR };
    f32::from(table[usize::from(byte.saturating_sub(32))]) / 1000.0
}

/// Finds word boundaries, retaining UTF-8 byte positions for inline styling.
pub(super) fn words(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.split_whitespace()
        .map(|word| ((word.as_ptr() as usize) - (text.as_ptr() as usize), word))
}

/// Splits text on character boundaries using caller-provided font metrics.
pub(super) fn split_measured(text: &str, max: f32, width: impl Fn(char) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut w = 0.0;
    for ch in text.chars() {
        let next = width(ch);
        if w + next > max && !line.is_empty() {
            lines.push(std::mem::take(&mut line));
            w = 0.0;
        }
        w += next;
        line.push(ch);
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }
    lines
}

/// Wraps whitespace-separated words using the caller’s spacing and metrics.
pub(super) fn wrap_words(
    text: &str,
    max: f32,
    gap: f32,
    width: impl Fn(char) -> f32,
    measure: impl Fn(&str) -> f32,
) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();
    for (_, word) in words(text) {
        for part in split_measured(word, max, &width) {
            if !current.is_empty() && measure(&current) + measure(&part) + gap > max {
                result.push(std::mem::take(&mut current));
            }
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(&part);
        }
    }
    result.push(current);
    result
}

/// Allocates column widths from measured table content.
pub(super) fn column_widths(
    headers: &[String],
    rows: &[Vec<String>],
    available: f32,
    padding: f32,
    measure: impl Fn(&str) -> f32,
) -> Vec<f32> {
    if headers.is_empty() {
        return Vec::new();
    }
    if headers.len() == 1 {
        return vec![available];
    }
    let count = headers.len();
    let equal = available / count as f32;
    let weights: Vec<_> = headers
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let widest = rows
                .iter()
                .filter_map(|row| row.get(i))
                .map(|cell| measure(cell))
                .fold(measure(name), f32::max);
            (widest + padding).clamp(equal * 0.55, available * 0.53)
        })
        .collect();
    let total: f32 = weights.iter().sum();
    weights
        .into_iter()
        .map(|width| width * available / total)
        .collect()
}
