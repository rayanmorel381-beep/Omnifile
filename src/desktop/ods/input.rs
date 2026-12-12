use super::value::{MAX_ROWS, MAX_SHEETS, bad, field, worksheet_name};
use crate::api::{ConvertError, OmniValue};
use std::collections::BTreeSet;

pub(super) struct Sheet<'a> {
    pub name: &'a str,
    pub headers: Option<&'a [String]>,
    pub rows: Rows<'a>,
}

pub(super) enum Rows<'a> {
    Array(&'a [OmniValue]),
    Table(&'a [Vec<OmniValue>]),
}

impl<'a> Rows<'a> {
    pub(super) fn visit(
        &self,
        mut emit: impl FnMut(&'a [OmniValue]) -> Result<(), ConvertError>,
    ) -> Result<(), ConvertError> {
        match self {
            Self::Array(rows) => {
                for row in *rows {
                    emit(
                        row.as_array()
                            .ok_or_else(|| bad("each sheet row must be an array"))?,
                    )?;
                }
            }
            Self::Table(rows) => {
                for row in *rows {
                    emit(row)?;
                }
            }
        }
        Ok(())
    }
}

pub(super) fn sheets(value: &OmniValue) -> Result<Vec<Sheet<'_>>, ConvertError> {
    if let Some((headers, rows)) = value.as_table() {
        if rows.len() + usize::from(!headers.is_empty()) > MAX_ROWS {
            return Err(bad("row limit exceeded"));
        }
        return Ok(vec![Sheet {
            name: "Sheet1",
            headers: (!headers.is_empty()).then_some(headers),
            rows: Rows::Table(rows),
        }]);
    }
    if let Some(rows) = value.as_array() {
        if rows.len() > MAX_ROWS {
            return Err(bad("row limit exceeded"));
        }
        return Ok(vec![Sheet {
            name: "Sheet1",
            headers: None,
            rows: Rows::Array(rows),
        }]);
    }
    let raw = field(value, "sheets")
        .and_then(OmniValue::as_array)
        .filter(|s| (1..=MAX_SHEETS).contains(&s.len()))
        .ok_or_else(|| bad("expected a workbook, table or array of rows"))?;
    let mut names = BTreeSet::new();
    raw.iter()
        .map(|sheet| {
            let name = field(sheet, "name")
                .and_then(OmniValue::as_str)
                .filter(|name| worksheet_name(name))
                .ok_or_else(|| bad("invalid sheet name"))?;
            if !names.insert(name) {
                return Err(bad("duplicate sheet name"));
            }
            let rows = field(sheet, "rows")
                .and_then(OmniValue::as_array)
                .filter(|rows| rows.len() <= MAX_ROWS)
                .ok_or_else(|| bad("missing rows or too many rows"))?;
            Ok(Sheet {
                name,
                headers: None,
                rows: Rows::Array(rows),
            })
        })
        .collect()
}
