use std::collections::BTreeSet;

use crate::core::omni::errors::ConvertError;

const MAX_INPUT: usize = 8 * 1024 * 1024;
const MAX_COLUMNS: usize = 1024;
const MAX_CELLS: usize = 250_000;

pub(crate) fn scan(input: &[u8], mut visit: impl FnMut(&str, bool)) -> Result<(), ConvertError> {
    if input.len() > MAX_INPUT {
        return Err(ConvertError::structure("TSV: input exceeds 8 MiB"));
    }
    let text =
        std::str::from_utf8(input).map_err(|error| ConvertError::parse(format!("TSV: {error}")))?;
    let mut lines = text.strip_prefix('\u{feff}').unwrap_or(text).lines();
    let header = lines
        .next()
        .ok_or_else(|| ConvertError::parse("TSV: missing header"))?;
    let fields = header.split('\t').collect::<BTreeSet<_>>();
    let width = header.split('\t').count();
    if width > MAX_COLUMNS || fields.len() != width || fields.contains("") || header.contains('\r')
    {
        return Err(ConvertError::structure(
            "TSV: invalid or duplicate column names",
        ));
    }
    visit(header, true);
    for (row, line) in lines.enumerate() {
        if row >= MAX_CELLS / width {
            return Err(ConvertError::structure("TSV: cell limit exceeded"));
        }
        if line.contains('\r') || line.split('\t').count() != width {
            return Err(ConvertError::structure(format!(
                "TSV: invalid row {}",
                row + 2
            )));
        }
        visit(line, false);
    }
    Ok(())
}

/// Validates a UTF-8 TSV with a header and rectangular rows.
pub fn validate_tsv(input: &[u8]) -> Result<(), ConvertError> {
    scan(input, |_, _| ())
}

use crate::core::omni::value::OmniValue;

/// Parses tab-separated text with unquoted cells and a header.
pub fn parse_tsv(input: &[u8]) -> Result<OmniValue, ConvertError> {
    let (mut headers, mut rows) = (Vec::new(), Vec::new());
    crate::desktop::tsv::parser::scan(input, |line, is_header| {
        let fields = line.split('\t').map(str::to_owned);
        if is_header {
            headers = fields.collect();
        } else {
            rows.push(fields.map(OmniValue::String).collect());
        }
    })?;
    Ok(OmniValue::Table { headers, rows })
}
