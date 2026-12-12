use crate::core::omni::{errors::ConvertError, value::OmniValue};

pub(super) const MIME: &str = "application/vnd.oasis.opendocument.text";
pub(super) const MAX_TEXT: usize = 8 * 1024 * 1024;
pub(super) const MAX_BLOCKS: usize = 10_000;
pub(super) const MAX_ROWS: usize = 10_000;
pub(super) const MAX_COLS: usize = 1024;
const MAX_CELLS: usize = 250_000;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Style {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

pub(super) struct Run {
    pub text: String,
    pub style: Style,
}

impl Run {
    pub fn to_value(&self) -> OmniValue {
        let mut fields = vec![entry("@type", "text"), entry("text", self.text.clone())];
        for (name, on) in [
            ("bold", self.style.bold),
            ("italic", self.style.italic),
            ("underline", self.style.underline),
        ] {
            if on {
                fields.push((name.into(), OmniValue::Bool(true)));
            }
        }
        OmniValue::Map(fields)
    }
}

#[derive(Default)]
pub(super) struct Budget {
    text: usize,
    cells: usize,
}

impl Budget {
    pub fn text(&mut self, len: usize) -> Result<(), ConvertError> {
        self.text = self.text.saturating_add(len);
        if self.text > MAX_TEXT {
            return Err(bad("expanded text is larger than 8 MiB"));
        }
        Ok(())
    }

    pub fn cells(&mut self, count: usize) -> Result<(), ConvertError> {
        self.cells = self.cells.saturating_add(count);
        if self.cells > MAX_CELLS {
            return Err(bad("expanded table has too many cells"));
        }
        Ok(())
    }
}

pub(super) fn bad(reason: &str) -> ConvertError {
    ConvertError::structure(format!("ODT: {reason}"))
}

pub(super) fn entry(key: &str, val: impl Into<String>) -> (String, OmniValue) {
    (key.to_owned(), OmniValue::String(val.into()))
}

pub(super) fn repeat(value: Option<&str>, max: usize) -> Result<usize, ConvertError> {
    let Some(value) = value else { return Ok(1) };
    value
        .parse()
        .ok()
        .filter(|n| (1..=max).contains(n))
        .ok_or_else(|| bad("invalid or excessive repetition count"))
}
