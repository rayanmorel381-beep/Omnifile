use crate::core::omni::errors::ConvertError;

pub(crate) fn write_line<'a>(
    out: &mut String,
    fields: impl Iterator<Item = &'a str>,
) -> Result<(), ConvertError> {
    for (idx, field) in fields.enumerate() {
        if field.contains(['\t', '\n', '\r']) {
            return Err(ConvertError::structure(
                "TSV: fields cannot contain tab or line breaks",
            ));
        }
        if idx != 0 {
            out.push('\t');
        }
        out.push_str(field);
    }
    out.push('\n');
    Ok(())
}

use crate::core::omni::renderer::compact_string;
use crate::core::omni::value::OmniValue;
fn append<'a>(
    out: &mut String,
    row: impl Iterator<Item = &'a OmniValue>,
) -> Result<(), ConvertError> {
    let values = row.map(compact_string).collect::<Vec<_>>();
    write_line(out, values.iter().map(String::as_str))
}

fn bad_shape() -> ConvertError {
    ConvertError::structure("TSV: expected a rectangular table or an array of matching records")
}

/// Writes an OmniValue table or a nonempty array of uniform records as UTF-8 TSV.
pub fn write_tsv(value: &OmniValue) -> Result<String, ConvertError> {
    let mut out = String::new();
    if let Some((headers, rows)) = value.as_table() {
        if headers.is_empty() || rows.iter().any(|row| row.len() != headers.len()) {
            return Err(bad_shape());
        }
        write_line(&mut out, headers.iter().map(String::as_str))?;
        for row in rows {
            append(&mut out, row.iter())?;
        }
    } else {
        let rows = value.as_array().ok_or_else(bad_shape)?;
        let first = rows
            .first()
            .and_then(OmniValue::as_map)
            .ok_or_else(bad_shape)?;
        if first.is_empty() {
            return Err(bad_shape());
        }
        let headers = first
            .iter()
            .map(|(key, _)| key.as_str())
            .collect::<Vec<_>>();
        write_line(&mut out, headers.iter().copied())?;
        for row in rows {
            let map = row.as_map().ok_or_else(bad_shape)?;
            if map.len() != headers.len() {
                return Err(bad_shape());
            }
            let values = headers
                .iter()
                .map(|key| {
                    map.iter()
                        .find(|(name, _)| name == key)
                        .map(|(_, value)| value)
                        .ok_or_else(bad_shape)
                })
                .collect::<Result<Vec<_>, _>>()?;
            append(&mut out, values.into_iter())?;
        }
    }
    crate::desktop::tsv::validate_tsv(out.as_bytes())?;
    Ok(out)
}
