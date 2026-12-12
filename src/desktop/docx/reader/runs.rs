use crate::api::{ConvertError, OmniValue};

use super::body::alternate;
use crate::desktop::docx::{
    value::{InlineStyle, MAX_DEPTH, invalid},
    xml::{Word, children, local},
};

pub(super) fn collect_runs(
    word: &Word<'_>,
    node: &OmniValue,
    style: InlineStyle,
    runs: &mut Vec<(InlineStyle, String)>,
    depth: usize,
) -> Result<(), ConvertError> {
    if depth > MAX_DEPTH {
        return Err(invalid("inline nesting limit exceeded"));
    }
    for child in children(node) {
        match word.name(child) {
            Some("r") => {
                let style = word.child(child, "rPr").map_or(style, |props| InlineStyle {
                    bold: switch(word, props, "b"),
                    italic: switch(word, props, "i"),
                    underline: switch(word, props, "u"),
                });
                collect_runs(word, child, style, runs, depth + 1)?;
            }
            Some("t") => {
                for text in children(child).iter().filter_map(OmniValue::as_str) {
                    append(runs, style, text);
                }
            }
            Some("br" | "cr") => append(runs, style, "\n"),
            Some("tab" | "ptab") => append(runs, style, "\t"),
            Some("noBreakHyphen") => append(runs, style, "\u{2011}"),
            Some("softHyphen") => append(runs, style, "\u{00ad}"),
            Some(
                "hyperlink" | "smartTag" | "fldSimple" | "customXml" | "ins" | "moveTo"
                | "sdtContent",
            ) => collect_runs(word, child, style, runs, depth + 1)?,
            Some("sdt") => {
                if let Some(content) = word.child(child, "sdtContent") {
                    collect_runs(word, content, style, runs, depth + 1)?;
                }
            }
            _ if local(child) == "AlternateContent" => {
                if let Some(branch) = alternate(child) {
                    collect_runs(word, branch, style, runs, depth + 1)?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn append(runs: &mut Vec<(InlineStyle, String)>, style: InlineStyle, text: &str) {
    if let Some((last_style, last_text)) = runs.last_mut()
        && *last_style == style
    {
        last_text.push_str(text);
    } else if !text.is_empty() {
        runs.push((style, text.to_owned()));
    }
}

fn switch(word: &Word<'_>, props: &OmniValue, name: &str) -> bool {
    word.child(props, name)
        .is_some_and(|n| !matches!(word.attr(n, "val"), Some("0" | "false" | "off" | "none")))
}
