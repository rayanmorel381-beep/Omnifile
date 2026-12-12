//! Markdown inline span parsing and validation helpers.

use super::error::{MdError, MdErrorKind};

/// Inline Markdown span produced by the inline parser.
#[derive(Debug, Clone, PartialEq)]
pub enum MdInline {
    /// Plain text span with no special formatting.
    Text(String),
    /// Bold / strong emphasis span.
    Bold(String),
    /// Italic / emphasis span.
    Italic(String),
    /// Inline code span.
    Code(String),
    /// Hyperlink with visible text and target URL.
    Link {
        /// Visible text for the link.
        text: String,
        /// Target URL or link destination.
        url: String,
    },
    /// Image span with alt text and source URL.
    Image {
        /// Alternative text for the image.
        alt: String,
        /// Source URL or path for the image.
        url: String,
    },
    /// Inline math span.
    Math(String),
}

/// Parses a Markdown paragraph fragment into inline spans.
///
/// `base_offset` is threaded into any reported error so callers can map the
/// failure back to the original source document.
pub fn parse_inline(text: &str, base_offset: usize) -> Result<Vec<MdInline>, MdError> {
    let bytes = text.as_bytes();
    let mut spans: Vec<MdInline> = Vec::new();
    let mut idx = 0usize;
    let mut text_start = 0usize;

    let flush_text = |spans: &mut Vec<MdInline>, text: &str, start: usize, end: usize| {
        if start < end {
            spans.push(MdInline::Text(text[start..end].to_owned()));
        }
    };

    while idx < bytes.len() {
        match bytes[idx] {
            b'\\'
                if bytes.get(idx + 1).is_some_and(u8::is_ascii_punctuation)
                    && bytes[idx + 1] != b'(' =>
            {
                flush_text(&mut spans, text, text_start, idx);
                spans.push(MdInline::Text(text[idx + 1..idx + 2].to_owned()));
                idx += 2;
                text_start = idx;
            }
            b'`' => {
                flush_text(&mut spans, text, text_start, idx);
                let (content, end) = parse_code_span(bytes, idx, base_offset)?;
                spans.push(MdInline::Code(content));
                idx = end;
                text_start = idx;
            }
            b'*' | b'_' => {
                let marker = bytes[idx];
                let double = idx + 1 < bytes.len() && bytes[idx + 1] == marker;
                let close_marker: &[u8] = if double {
                    if marker == b'*' { b"**" } else { b"__" }
                } else {
                    if marker == b'*' { b"*" } else { b"_" }
                };
                let skip = if double { 2 } else { 1 };
                if let Some(close_pos) = find_str(bytes, idx + skip, close_marker) {
                    flush_text(&mut spans, text, text_start, idx);
                    let inner = text[idx + skip..close_pos].to_owned();
                    if double {
                        spans.push(MdInline::Bold(inner));
                    } else {
                        spans.push(MdInline::Italic(inner));
                    }
                    idx = close_pos + skip;
                    text_start = idx;
                } else {
                    idx += 1;
                }
            }
            b'$' if idx + 1 < bytes.len() && bytes[idx + 1] == b'(' => {
                flush_text(&mut spans, text, text_start, idx);
                if let Some(close) = find_str(bytes, idx + 2, b")") {
                    let math = text[idx + 2..close].to_owned();
                    spans.push(MdInline::Math(math));
                    idx = close + 1;
                    text_start = idx;
                } else {
                    idx += 1;
                }
            }
            b'\\' if idx + 1 < bytes.len() && bytes[idx + 1] == b'(' => {
                flush_text(&mut spans, text, text_start, idx);
                if let Some(close) = find_slice(bytes, idx + 2, b"\\)") {
                    let math = text[idx + 2..close].to_owned();
                    spans.push(MdInline::Math(math));
                    idx = close + 2;
                    text_start = idx;
                } else {
                    idx += 1;
                }
            }
            b'!' if idx + 1 < bytes.len() && bytes[idx + 1] == b'[' => {
                if let Some((alt, url, end)) = parse_link_or_image(bytes, text, idx + 1) {
                    flush_text(&mut spans, text, text_start, idx);
                    spans.push(MdInline::Image { alt, url });
                    idx = end;
                    text_start = idx;
                } else {
                    idx += 1;
                }
            }
            b'[' => {
                if bytes.get(idx + 1..idx + 3) == Some(b"![")
                    && let Some((_, _, end)) = parse_link_or_image(bytes, text, idx)
                    && let Some((alt, url, image_end)) = parse_link_or_image(bytes, text, idx + 2)
                    && bytes.get(image_end..image_end + 2) == Some(b"](")
                {
                    flush_text(&mut spans, text, text_start, idx);
                    spans.push(MdInline::Image { alt, url });
                    idx = end;
                    text_start = idx;
                    continue;
                }
                if let Some((link_text, url, end)) = parse_link_or_image(bytes, text, idx) {
                    flush_text(&mut spans, text, text_start, idx);
                    spans.push(MdInline::Link {
                        text: link_text,
                        url,
                    });
                    idx = end;
                    text_start = idx;
                } else {
                    idx += 1;
                }
            }
            b'<' => {
                let end = skip_autolink(bytes, idx);
                if end > idx + 1 {
                    flush_text(&mut spans, text, text_start, idx);
                    let url = text[idx + 1..end - 1].to_owned();
                    if !url.contains(':') && !url.contains('@') {
                        spans.push(MdInline::Text(text[idx..end].to_owned()));
                        idx = end;
                        text_start = idx;
                        continue;
                    }
                    spans.push(MdInline::Link {
                        text: url.clone(),
                        url,
                    });
                    idx = end;
                    text_start = idx;
                } else {
                    idx += 1;
                }
            }
            _ => {
                idx += 1;
            }
        }
    }

    flush_text(&mut spans, text, text_start, bytes.len());
    Ok(spans)
}

/// Validates inline Markdown without allocating a full higher-level AST.
pub fn validate_inline(text: &str, base_offset: usize) -> Result<(), MdError> {
    parse_inline(text, base_offset)?;
    Ok(())
}

fn parse_code_span(
    bytes: &[u8],
    start: usize,
    base_offset: usize,
) -> Result<(String, usize), MdError> {
    let mut open_len = 0usize;
    let mut idx = start;
    while idx < bytes.len() && bytes[idx] == b'`' {
        open_len += 1;
        idx += 1;
    }
    let content_start = idx;
    let end = validate_code_span(bytes, start, base_offset)?;
    let close_start = end - open_len;
    let raw = core::str::from_utf8(&bytes[content_start..close_start])
        .map_err(|_| MdError::new(MdErrorKind::InvalidUtf8, base_offset + content_start))?;
    Ok((raw.to_owned(), end))
}

fn find_str(bytes: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    find_slice(bytes, from, needle)
}

fn find_slice(bytes: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    let end = bytes.len().saturating_sub(needle.len() - 1);
    let mut i = from;
    while i < end {
        if &bytes[i..i + needle.len()] == needle {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn parse_link_or_image(
    bytes: &[u8],
    text: &str,
    bracket_start: usize,
) -> Option<(String, String, usize)> {
    let total_end = skip_bracket_span(bytes, bracket_start)?;
    if total_end == 0 || bytes.get(total_end - 1) != Some(&b')') {
        return None;
    }
    let mut idx = bracket_start + 1;
    let mut depth = 1usize;
    while idx < bytes.len() && depth > 0 {
        match bytes[idx] {
            b'[' => depth += 1,
            b']' => depth -= 1,
            b'\\' if idx + 1 < bytes.len() => {
                idx += 1;
            }
            _ => {}
        }
        idx += 1;
    }
    if depth > 0 {
        return None;
    }
    let label = text[bracket_start + 1..idx - 1].to_owned();
    if idx >= bytes.len() || bytes[idx] != b'(' {
        return None;
    }
    let url_raw = text[idx + 1..total_end - 1].trim().to_owned();
    Some((label, url_raw, total_end))
}

fn validate_code_span(bytes: &[u8], start: usize, base_offset: usize) -> Result<usize, MdError> {
    let mut open_len = 0usize;
    let mut idx = start;
    while idx < bytes.len() && bytes[idx] == b'`' {
        open_len += 1;
        idx += 1;
    }

    while idx < bytes.len() {
        if bytes[idx] == b'`' {
            let run_start = idx;
            while idx < bytes.len() && bytes[idx] == b'`' {
                idx += 1;
            }
            if idx - run_start == open_len {
                return Ok(idx);
            }
        } else {
            idx += 1;
        }
    }

    Err(MdError::new(
        MdErrorKind::UnterminatedCodeSpan,
        base_offset + start,
    ))
}

fn skip_autolink(bytes: &[u8], start: usize) -> usize {
    let mut idx = start + 1;
    while idx < bytes.len() {
        match bytes[idx] {
            b'>' => return idx + 1,
            b' ' | b'\n' | b'\r' => return start + 1,
            _ => idx += 1,
        }
    }
    start + 1
}

fn skip_bracket_span(bytes: &[u8], start: usize) -> Option<usize> {
    let mut idx = start + 1;
    let mut depth = 1usize;

    while idx < bytes.len() && depth > 0 {
        match bytes[idx] {
            b'[' => depth += 1,
            b']' => depth -= 1,
            b'\\' if idx + 1 < bytes.len() => {
                idx += 1;
            }
            _ => {}
        }
        idx += 1;
    }

    if depth > 0 {
        return None;
    }

    if idx < bytes.len() && bytes[idx] == b'(' {
        idx += 1;
        let mut paren_depth = 1usize;
        while idx < bytes.len() && paren_depth > 0 {
            match bytes[idx] {
                b'(' => paren_depth += 1,
                b')' => paren_depth -= 1,
                b'\\' if idx + 1 < bytes.len() => {
                    idx += 1;
                }
                _ => {}
            }
            idx += 1;
        }
        if paren_depth > 0 {
            return None;
        }
        return Some(idx);
    }

    if idx < bytes.len() && bytes[idx] == b'[' {
        idx += 1;
        while idx < bytes.len() && bytes[idx] != b']' {
            idx += 1;
        }
        if idx < bytes.len() {
            return Some(idx + 1);
        }
        return None;
    }

    Some(idx)
}
