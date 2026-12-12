use super::{
    text::valid_xml,
    value::{MAX_CELLS, MAX_COL, MAX_PART_BYTES, MAX_ROW, MAX_SHEETS, bad, get},
};
use crate::core::omni::{errors::ConvertError, value::OmniValue as Value};
use std::collections::BTreeSet;

pub(super) enum Row<'a> {
    Headers(&'a [String]),
    Cells(&'a [Value]),
}

impl Row<'_> {
    fn len(&self) -> usize {
        match self {
            Self::Headers(c) => c.len(),
            Self::Cells(c) => c.len(),
        }
    }
}

pub(super) struct Sheet<'a> {
    pub name: &'a str,
    pub rows: Vec<Row<'a>>,
}

pub(super) fn sheets(value: &Value) -> Result<Vec<Sheet<'_>>, ConvertError> {
    let books = if let Some(sheets) = get(value, "sheets") {
        let sheets = sheets
            .as_array()
            .ok_or_else(|| bad("sheets must be an array"))?;
        if sheets.is_empty() || sheets.len() > MAX_SHEETS {
            return Err(bad("invalid sheet count"));
        }
        sheets
            .iter()
            .map(|sheet| {
                let name = get(sheet, "name")
                    .and_then(Value::as_str)
                    .ok_or_else(|| bad("missing sheet name"))?;
                let rows = get(sheet, "rows").ok_or_else(|| bad("missing sheet rows"))?;
                Ok(Sheet {
                    name,
                    rows: rows_from_values(rows)?,
                })
            })
            .collect::<Result<Vec<_>, ConvertError>>()?
    } else if let Some((headers, rows)) = value.as_table() {
        if rows.len() >= MAX_CELLS {
            return Err(bad("too many worksheet rows"));
        }
        let rows = std::iter::once(Row::Headers(headers))
            .chain(rows.iter().map(|row| Row::Cells(row)))
            .collect();
        vec![Sheet {
            name: "Sheet1",
            rows,
        }]
    } else if value.as_array().is_some() {
        vec![Sheet {
            name: "Sheet1",
            rows: rows_from_values(value)?,
        }]
    } else {
        return Err(bad("expected a workbook, table or array of rows"));
    };
    let mut names = BTreeSet::new();
    let mut count = 0usize;
    let mut bytes = 0usize;
    for sheet in &books {
        let name = sheet.name;
        if name.is_empty()
            || name.encode_utf16().count() > 31
            || !valid_xml(name)
            || name.chars().any(|ch| ch.is_control())
            || name.contains(['[', ']', ':', '*', '?', '/', '\\'])
            || name.starts_with('\'')
            || name.ends_with('\'')
            || !names.insert(name.to_lowercase())
        {
            return Err(bad("invalid or duplicate worksheet name"));
        }
        if sheet.rows.len() > MAX_ROW {
            return Err(bad("worksheet exceeds maximum row count"));
        }
        for row in &sheet.rows {
            if row.len() > MAX_COL {
                return Err(bad("worksheet exceeds maximum column count"));
            }
            count = count
                .checked_add(row.len() + 1)
                .filter(|n| *n <= MAX_CELLS)
                .ok_or_else(|| bad("expanded workbook exceeds its cell budget"))?;
            let row_bytes = match row {
                Row::Headers(headers) => headers
                    .iter()
                    .map(|text| text.len())
                    .fold(0usize, usize::saturating_add),
                Row::Cells(cells) => cells
                    .iter()
                    .map(cell_text_bytes)
                    .fold(0usize, usize::saturating_add),
            };
            bytes = bytes
                .checked_add(row_bytes)
                .filter(|n| *n <= MAX_PART_BYTES)
                .ok_or_else(|| bad("expanded workbook exceeds its text budget"))?;
        }
    }
    Ok(books)
}

fn rows_from_values(value: &Value) -> Result<Vec<Row<'_>>, ConvertError> {
    let rows = value
        .as_array()
        .ok_or_else(|| bad("rows must be an array"))?;
    if rows.len() > MAX_CELLS {
        return Err(bad("too many worksheet rows"));
    }
    rows.iter()
        .map(|row| {
            row.as_array()
                .map(Row::Cells)
                .ok_or_else(|| bad("row must be an array"))
        })
        .collect()
}

fn cell_text_bytes(cell: &Value) -> usize {
    fn scalar_text_bytes(cell: &Value) -> usize {
        cell.as_str()
            .or_else(|| get(cell, "error").and_then(Value::as_str))
            .or_else(|| get(cell, "date").and_then(Value::as_str))
            .map_or(0, str::len)
    }
    get(cell, "formula").and_then(Value::as_str).map_or_else(
        || scalar_text_bytes(cell),
        |formula| {
            formula
                .len()
                .saturating_add(get(cell, "value").map_or(0, scalar_text_bytes))
        },
    )
}
