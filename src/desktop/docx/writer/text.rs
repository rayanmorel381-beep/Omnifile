use std::fmt::Write as _;

use crate::api::{ConvertError, OmniValue, compact_string};
use crate::desktop::docx::{
    value::{Budget, InlineStyle, MAX_COLS, MAX_XML, invalid},
    xml::field,
};

pub(super) fn paragraph(
    out: &mut String,
    plain: &str,
    level: Option<i64>,
    spans: Option<&[OmniValue]>,
) -> Result<(), ConvertError> {
    out.push_str("<w:p>");
    if let Some(level) = level {
        write!(out, "<w:pPr><w:pStyle w:val=\"Heading{level}\"/></w:pPr>").unwrap();
    }
    match spans {
        Some(spans) if !spans.is_empty() => {
            for span in spans {
                let text = field(span, "text")
                    .and_then(OmniValue::as_str)
                    .ok_or_else(|| invalid("span requires text"))?;
                let color = |name| {
                    field(span, name)
                        .and_then(OmniValue::as_bool)
                        .unwrap_or(false)
                };
                run(
                    out,
                    text,
                    InlineStyle {
                        bold: color("bold"),
                        italic: color("italic"),
                        underline: color("underline"),
                    },
                )?;
            }
        }
        _ if !plain.is_empty() => run(out, plain, InlineStyle::default())?,
        _ => {}
    }
    out.push_str("</w:p>");
    if out.len() > MAX_XML {
        return Err(invalid("document XML exceeds size limit"));
    }
    Ok(())
}

pub(super) fn table(
    out: &mut String,
    rows: &[&[OmniValue]],
    budget: &mut Budget,
) -> Result<(), ConvertError> {
    let columns = rows.iter().map(|row| row.len()).max().unwrap_or(0);
    if columns == 0 || columns > MAX_COLS {
        return Err(invalid("invalid table column count"));
    }
    let width = 8640 / columns;
    out.push_str("<w:tbl><w:tblPr><w:tblW w:w=\"0\" w:type=\"auto\"/></w:tblPr><w:tblGrid>");
    for _ in 0..columns {
        write!(out, "<w:gridCol w:w=\"{width}\"/>").unwrap();
    }
    out.push_str("</w:tblGrid>");
    for row in rows {
        budget.block(0)?;
        out.push_str("<w:tr>");
        for col in 0..columns {
            budget.cell()?;
            out.push_str("<w:tc>");
            let text = row.get(col).map(compact_string).unwrap_or_default();
            paragraph(out, &text, None, None)?;
            out.push_str("</w:tc>");
        }
        out.push_str("</w:tr>");
    }
    out.push_str("</w:tbl>");
    Ok(())
}

fn run(out: &mut String, text: &str, style: InlineStyle) -> Result<(), ConvertError> {
    if text.len() > MAX_XML.saturating_sub(out.len()) {
        return Err(invalid("document XML exceeds size limit"));
    }
    out.push_str("<w:r>");
    if style != InlineStyle::default() {
        out.push_str("<w:rPr>");
        if style.bold {
            out.push_str("<w:b/>");
        }
        if style.italic {
            out.push_str("<w:i/>");
        }
        if style.underline {
            out.push_str("<w:u w:val=\"single\"/>");
        }
        out.push_str("</w:rPr>");
    }
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((index, c)) = chars.next() {
        if matches!(c, '\t' | '\r' | '\n') {
            element_text(out, &text[start..index])?;
            out.push_str(if c == '\t' { "<w:tab/>" } else { "<w:br/>" });
            start = index + c.len_utf8();
            if c == '\r' && chars.peek().is_some_and(|(_, next)| *next == '\n') {
                chars.next();
                start += 1;
            }
        }
    }
    element_text(out, &text[start..])?;
    out.push_str("</w:r>");
    Ok(())
}

fn element_text(out: &mut String, text: &str) -> Result<(), ConvertError> {
    if text.is_empty() {
        return Ok(());
    }
    out.push_str("<w:t xml:space=\"preserve\">");
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\u{0}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => {
                return Err(invalid("character not allowed in XML 1.0"));
            }
            c => out.push(c),
        }
        if out.len() > MAX_XML {
            return Err(invalid("document XML exceeds size limit"));
        }
    }
    out.push_str("</w:t>");
    Ok(())
}
