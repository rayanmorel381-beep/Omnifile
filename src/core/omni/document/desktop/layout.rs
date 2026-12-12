//! Measured document layout, independent of fonts, page syntax and output format.

/// Keeps an oversized block on its first page rather than emitting a blank page.
pub(crate) fn needs_new_page(cursor: f32, height: f32, top: f32, bottom: f32) -> bool {
    cursor - height < bottom && cursor < top
}

/// Fits a positive-sized image into the available area without stretching it.
pub(crate) fn fit_image(w: f32, h: f32, max_w: f32, max_h: f32, max_scale: f32) -> (f32, f32) {
    let scale = max_scale.min(max_w / w).min(max_h / h);
    (w * scale, h * scale)
}

/// Finds word boundaries, retaining UTF-8 byte positions for inline styling.
pub(crate) fn words(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.split_whitespace()
        .map(|word| ((word.as_ptr() as usize) - (text.as_ptr() as usize), word))
}

/// Splits text on character boundaries using caller-provided font metrics.
pub(crate) fn split_measured(text: &str, max: f32, width: impl Fn(char) -> f32) -> Vec<String> {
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
pub(crate) fn wrap_words(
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
pub(crate) fn column_widths(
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
