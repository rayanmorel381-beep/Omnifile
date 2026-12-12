use crate::core::omni::{errors::ConvertError, value::OmniValue};

use super::{
    inline::runs,
    parser::{body, document},
    styles::Styles,
    table,
    value::{Budget, MAX_BLOCKS, bad, entry, repeat},
    xml::{attr, children, tag},
};

/// Reads document blocks in order and exposes their plain-text rendering.
pub(crate) fn read(input: &[u8]) -> Result<OmniValue, ConvertError> {
    let (doc, global_styles) = document(input)?;
    let styles = Styles::collect(&doc, global_styles.as_ref());
    let mut reader = Reader {
        styles,
        text: String::new(),
        blocks: Vec::new(),
        budget: Budget::default(),
    };
    reader.walk(body(&doc).ok_or_else(|| bad("missing office:text"))?)?;
    Ok(OmniValue::Map(vec![
        entry("text", reader.text),
        ("blocks".into(), OmniValue::Array(reader.blocks)),
    ]))
}

struct Reader {
    styles: Styles,
    text: String,
    blocks: Vec<OmniValue>,
    budget: Budget,
}

impl Reader {
    fn walk(&mut self, root: &OmniValue) -> Result<(), ConvertError> {
        for node in children(root) {
            match tag(node) {
                "text:p" | "text:h" => {
                    let kind = if tag(node) == "text:h" {
                        "heading"
                    } else {
                        "paragraph"
                    };
                    let runs = runs(node, &self.styles, &mut self.budget)?;
                    let text: String = runs.iter().map(|r| r.text.as_str()).collect();
                    let mut block = vec![entry("@type", kind), entry("text", text.clone())];
                    if kind == "heading" {
                        let level = repeat(attr(node, "text:outline-level"), 255)?;
                        block.push(("level".into(), OmniValue::Integer(level as i64)));
                    }
                    if runs.iter().any(|run| run.style != Default::default()) {
                        block.push((
                            "spans".into(),
                            OmniValue::Array(runs.iter().map(|r| r.to_value()).collect()),
                        ));
                    }
                    self.push(block, &text)?;
                }
                "table:table" => {
                    let rows = table::rows(node, &self.styles, &mut self.budget)?;
                    let text = rows
                        .iter()
                        .map(|row| row.join("\t"))
                        .collect::<Vec<_>>()
                        .join("\n");
                    let rows = rows
                        .into_iter()
                        .map(|row| {
                            OmniValue::Array(row.into_iter().map(OmniValue::String).collect())
                        })
                        .collect();
                    self.push(
                        vec![
                            entry("@type", "table"),
                            ("rows".into(), OmniValue::Array(rows)),
                        ],
                        &text,
                    )?;
                }
                "text:section" | "text:list" | "text:list-item" | "text:list-header"
                | "text:index-body" => self.walk(node)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn push(&mut self, fields: Vec<(String, OmniValue)>, text: &str) -> Result<(), ConvertError> {
        if self.blocks.len() >= MAX_BLOCKS {
            return Err(bad("document has too many blocks"));
        }
        if !self.blocks.is_empty() {
            self.budget.text(1)?;
            self.text.push('\n');
        }
        self.text.push_str(text);
        self.blocks.push(OmniValue::Map(fields));
        Ok(())
    }
}
