use super::{
    styles::Styles,
    value::{Budget, MAX_TEXT, Run, Style, repeat},
    xml::{attr, children, tag},
};
use crate::core::omni::{errors::ConvertError, value::OmniValue};

pub(super) fn runs(
    node: &OmniValue,
    styles: &Styles,
    budget: &mut Budget,
) -> Result<Vec<Run>, ConvertError> {
    let mut output = Inline {
        runs: Vec::new(),
        pending_space: None,
        budget,
    };
    let style = styles.apply(attr(node, "text:style-name"), Style::default());
    for child in children(node) {
        output.visit(child, styles, style)?;
    }
    Ok(output.runs)
}

struct Inline<'a> {
    runs: Vec<Run>,
    pending_space: Option<Style>,
    budget: &'a mut Budget,
}

impl Inline<'_> {
    fn visit(
        &mut self,
        node: &OmniValue,
        styles: &Styles,
        base: Style,
    ) -> Result<(), ConvertError> {
        if let Some(text) = node.as_str() {
            return self.literal(text, base);
        }
        let style = styles.apply(attr(node, "text:style-name"), base);
        match tag(node) {
            "text:s" => {
                self.flush_space()?;
                let count = repeat(attr(node, "text:c"), MAX_TEXT)?;
                self.budget.text(count)?;
                self.run(style).extend(std::iter::repeat_n(' ', count));
            }
            "text:tab" | "text:line-break" => {
                self.flush_space()?;
                self.budget.text(1)?;
                self.run(style)
                    .push(if tag(node) == "text:tab" { '\t' } else { '\n' });
            }
            "office:annotation" | "text:note-body" | "text:ruby-text" => {}
            "text:span"
            | "text:a"
            | "text:ruby"
            | "text:ruby-base"
            | "text:meta"
            | "text:meta-field"
            | "text:note"
            | "text:note-citation"
            | "text:date"
            | "text:time"
            | "text:page-number"
            | "text:reference-ref"
            | "text:bookmark-ref"
            | "text:sequence"
            | "text:variable-get"
            | "text:user-field-get" => {
                for child in children(node) {
                    self.visit(child, styles, style)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn literal(&mut self, text: &str, style: Style) -> Result<(), ConvertError> {
        for ch in text.chars() {
            if matches!(ch, ' ' | '\t' | '\r' | '\n') {
                if !self.runs.is_empty() && self.pending_space.is_none() {
                    self.pending_space = Some(style);
                }
            } else {
                self.flush_space()?;
                self.budget.text(ch.len_utf8())?;
                self.run(style).push(ch);
            }
        }
        Ok(())
    }

    fn flush_space(&mut self) -> Result<(), ConvertError> {
        if let Some(style) = self.pending_space.take() {
            self.budget.text(1)?;
            self.run(style).push(' ');
        }
        Ok(())
    }

    fn run(&mut self, style: Style) -> &mut String {
        if self.runs.last().is_none_or(|run| run.style != style) {
            self.runs.push(Run {
                text: String::new(),
                style,
            });
        }
        &mut self.runs.last_mut().expect("a run was selected").text
    }
}
