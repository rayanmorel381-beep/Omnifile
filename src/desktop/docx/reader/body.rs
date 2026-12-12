use super::runs::collect_runs;
use crate::api::{ConvertError, OmniValue};

use super::super::{
    value::{Budget, InlineStyle, MAX_COLS, MAX_DEPTH, invalid},
    xml::{Word, children, local},
};

pub(in crate::desktop::docx) fn read_body(
    word: &Word<'_>,
    body: &OmniValue,
    styles: &[(String, i64)],
) -> Result<OmniValue, ConvertError> {
    let mut state = Reader {
        word,
        styles,
        budget: Budget::new(),
    };
    let mut blocks = Vec::new();
    let mut text = Vec::new();
    state.blocks(body, &mut blocks, &mut text, 0)?;
    Ok(OmniValue::Map(vec![
        ("text".into(), OmniValue::String(text.join("\n"))),
        ("blocks".into(), OmniValue::Array(blocks)),
    ]))
}

struct Reader<'a, 'b> {
    word: &'a Word<'b>,
    styles: &'a [(String, i64)],
    budget: Budget,
}

impl Reader<'_, '_> {
    fn blocks(
        &mut self,
        node: &OmniValue,
        blocks: &mut Vec<OmniValue>,
        text: &mut Vec<String>,
        depth: usize,
    ) -> Result<(), ConvertError> {
        if depth > MAX_DEPTH {
            return Err(invalid("document nesting limit exceeded"));
        }
        for item in children(node) {
            match self.word.name(item) {
                Some("p") => {
                    self.budget.block(depth)?;
                    let (block, plain) = self.paragraph(item)?;
                    blocks.push(block);
                    text.push(plain);
                }
                Some("tbl") => {
                    self.budget.block(depth)?;
                    let rows = self.table(item, text, depth + 1)?;
                    blocks.push(OmniValue::Map(vec![
                        ("@type".into(), OmniValue::String("table".into())),
                        ("rows".into(), OmniValue::Array(rows)),
                    ]));
                }
                Some("sdt") => {
                    if let Some(content) = self.word.child(item, "sdtContent") {
                        self.blocks(content, blocks, text, depth + 1)?;
                    }
                }
                Some("customXml" | "ins" | "moveTo") => {
                    self.blocks(item, blocks, text, depth + 1)?
                }
                _ if local(item) == "AlternateContent" => {
                    if let Some(branch) = alternate(item) {
                        self.blocks(branch, blocks, text, depth + 1)?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn paragraph(&self, node: &OmniValue) -> Result<(OmniValue, String), ConvertError> {
        let level = self.heading(node);
        let mut runs = Vec::new();
        collect_runs(self.word, node, InlineStyle::default(), &mut runs, 0)?;
        let text = runs
            .iter()
            .map(|(_, text)| text.as_str())
            .collect::<String>();
        let tag = if level.is_some() {
            "heading"
        } else {
            "paragraph"
        };
        let mut fields = vec![
            ("@type".into(), OmniValue::String(tag.into())),
            ("text".into(), OmniValue::String(text.clone())),
        ];
        if let Some(level) = level {
            fields.push(("level".into(), OmniValue::Integer(level)));
        }
        if runs
            .iter()
            .any(|(style, _)| *style != InlineStyle::default())
        {
            fields.push((
                "spans".into(),
                OmniValue::Array(
                    runs.into_iter()
                        .map(|(style, text)| style.annotate(text))
                        .collect(),
                ),
            ));
        }
        Ok((OmniValue::Map(fields), text))
    }

    fn heading(&self, node: &OmniValue) -> Option<i64> {
        let props = self.word.child(node, "pPr")?;
        if let Some(level) = self
            .word
            .child(props, "outlineLvl")
            .and_then(|n| self.word.attr(n, "val"))
            .and_then(|s| s.parse::<i64>().ok())
            .filter(|level| (0..9).contains(level))
        {
            return Some(level + 1);
        }
        let style = self.word.attr(self.word.child(props, "pStyle")?, "val")?;
        self.styles
            .iter()
            .find(|(name, _)| name == style)
            .map(|(_, level)| *level)
            .or_else(|| {
                style
                    .to_ascii_lowercase()
                    .strip_prefix("heading")?
                    .trim()
                    .parse::<i64>()
                    .ok()
                    .filter(|level| (1..=9).contains(level))
            })
    }

    fn table(
        &mut self,
        node: &OmniValue,
        text: &mut Vec<String>,
        depth: usize,
    ) -> Result<Vec<OmniValue>, ConvertError> {
        let mut rows = Vec::new();
        for row in children(node)
            .iter()
            .filter(|n| self.word.name(n) == Some("tr"))
        {
            self.budget.block(depth)?;
            let mut cells = Vec::new();
            for cell in children(row)
                .iter()
                .filter(|n| self.word.name(n) == Some("tc"))
            {
                self.budget.cell()?;
                if cells.len() >= MAX_COLS {
                    return Err(invalid("too many table columns"));
                }
                let mut blocks = Vec::new();
                let mut plain = Vec::new();
                self.blocks(cell, &mut blocks, &mut plain, depth + 1)?;
                cells.push(plain.join("\n"));
            }
            text.push(cells.join("\t"));
            rows.push(OmniValue::Array(
                cells.into_iter().map(OmniValue::String).collect(),
            ));
        }
        Ok(rows)
    }
}

pub(super) fn alternate(node: &OmniValue) -> Option<&OmniValue> {
    children(node)
        .iter()
        .find(|n| local(n) == "Fallback")
        .or_else(|| children(node).iter().find(|n| local(n) == "Choice"))
}
