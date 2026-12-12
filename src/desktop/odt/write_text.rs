use std::fmt::Write;

use crate::{
    core::omni::{errors::ConvertError, value::OmniValue},
    desktop::xml::writer::{XmlNode, write_xml},
};

use super::{
    value::{Budget, bad},
    xml::field,
};

pub(super) const MAX_XML: usize = 12 * 1024 * 1024;

pub(super) fn check_size(out: &str) -> Result<(), ConvertError> {
    if out.len() > MAX_XML {
        return Err(bad("serialised content exceeds 12 MiB"));
    }
    Ok(())
}

pub(super) fn text(out: &mut String, s: &str) -> Result<(), ConvertError> {
    if s.chars().any(|c| match c {
        '\t' | '\r' | '\n' => false,
        _ => c < ' ' || c == '\u{fffe}' || c == '\u{ffff}',
    }) {
        return Err(bad("text contains a character forbidden by XML 1.0"));
    }
    let mut remaining = s;
    while !remaining.is_empty() {
        let n = remaining
            .find([' ', '\t', '\r', '\n'])
            .unwrap_or(remaining.len());
        if n > 0 {
            out.push_str(&write_xml(&[XmlNode::Text(&remaining[..n])], false));
            remaining = &remaining[n..];
        } else if remaining.starts_with(' ') {
            let count = remaining.bytes().take_while(|&b| b == b' ').count();
            if count == 1 {
                out.push_str("<text:s/>");
            } else {
                write!(out, "<text:s text:c=\"{count}\"/>").expect("writing to a String");
            }
            remaining = &remaining[count..];
        } else {
            if remaining.starts_with('\t') {
                out.push_str("<text:tab/>");
            } else {
                out.push_str("<text:line-break/>");
            }
            remaining = &remaining[if remaining.starts_with("\r\n") { 2 } else { 1 }..];
        }
        check_size(out)?;
    }
    Ok(())
}

pub(super) fn spans(
    out: &mut String,
    spans: &[OmniValue],
    budget: &mut Budget,
) -> Result<(), ConvertError> {
    for span in spans {
        let kind = field(span, "@type").and_then(OmniValue::as_str);
        let text_value = field(span, "text")
            .and_then(OmniValue::as_str)
            .or_else(|| span.as_str())
            .ok_or_else(|| bad("span must contain text"))?;
        let flag = |name| field(span, name).and_then(OmniValue::as_bool) == Some(true);
        let mask = u8::from(flag("bold") || kind == Some("bold"))
            | (u8::from(flag("italic") || kind == Some("italic")) << 1)
            | (u8::from(flag("underline") || kind == Some("underline")) << 2);
        if mask != 0 {
            write!(out, "<text:span text:style-name=\"T{mask}\">").expect("writing to a String");
        }
        budget.text(text_value.len())?;
        text(out, text_value)?;
        if mask != 0 {
            out.push_str("</text:span>");
        }
        check_size(out)?;
    }
    Ok(())
}

pub(super) fn style_definitions(out: &mut String) {
    out.push_str("<office:automatic-styles>");
    for i in 1..8 {
        write!(
            out,
            "<style:style style:name=\"T{i}\" style:family=\"text\"><style:text-properties"
        )
        .expect("writing to a String");
        if i & 1 != 0 {
            out.push_str(" fo:font-weight=\"bold\"");
        }
        if i & 2 != 0 {
            out.push_str(" fo:font-style=\"italic\"");
        }
        if i & 4 != 0 {
            out.push_str(" style:text-underline-style=\"solid\" style:text-underline-width=\"auto\" style:text-underline-color=\"font-color\"");
        }
        out.push_str("/></style:style>");
    }
    out.push_str("</office:automatic-styles>");
}
