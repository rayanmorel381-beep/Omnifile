use crate::api::{ConvertError, OmniValue};

pub(super) const MAX_XML: usize = 16 * 1024 * 1024;
pub(super) const MAX_BLOCKS: usize = 32_000;
pub(super) const MAX_CELLS: usize = 100_000;
pub(super) const MAX_COLS: usize = 63;
pub(super) const MAX_DEPTH: usize = 32;

pub(super) fn invalid(message: &str) -> ConvertError {
    ConvertError::structure(format!("DOCX: {message}"))
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct InlineStyle {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl InlineStyle {
    pub fn annotate(self, text: String) -> OmniValue {
        let mut fields = vec![
            ("@type".into(), OmniValue::String("text".into())),
            ("text".into(), OmniValue::String(text)),
        ];
        for (name, enabled) in [
            ("bold", self.bold),
            ("italic", self.italic),
            ("underline", self.underline),
        ] {
            if enabled {
                fields.push((name.into(), OmniValue::Bool(true)));
            }
        }
        OmniValue::Map(fields)
    }
}

pub(super) struct Budget {
    blocks: usize,
    cells: usize,
}

impl Budget {
    pub fn new() -> Self {
        Self {
            blocks: 0,
            cells: 0,
        }
    }

    pub fn block(&mut self, depth: usize) -> Result<(), ConvertError> {
        self.blocks += 1;
        if depth > MAX_DEPTH || self.blocks > MAX_BLOCKS {
            return Err(invalid("document nesting or block limit exceeded"));
        }
        Ok(())
    }

    pub fn cell(&mut self) -> Result<(), ConvertError> {
        self.cells += 1;
        if self.cells > MAX_CELLS {
            return Err(invalid("table cell limit exceeded"));
        }
        Ok(())
    }
}
