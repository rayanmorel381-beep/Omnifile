use super::{
    cell::read_cell,
    value::{
        MAX_CELLS, MAX_COLUMNS, MAX_EXPANDED_TEXT, MAX_ROWS, MAX_SHEETS, bad, field_pair, text,
        text_size, worksheet_name,
    },
    xml::{Element, TABLE},
};
use crate::api::{ConvertError, OmniValue};
use std::collections::BTreeSet;

#[derive(Default)]
struct Budget {
    cells: usize,
    text: usize,
    rows: usize,
}

pub(super) fn workbook(spreadsheet: &Element) -> Result<OmniValue, ConvertError> {
    let mut budget = Budget::default();
    let mut sheets = Vec::new();
    let mut names = BTreeSet::new();
    for sheet in spreadsheet.children().filter(|n| n.is(TABLE, "table")) {
        if sheets.len() == MAX_SHEETS {
            return Err(bad("sheet limit exceeded"));
        }
        let name = sheet
            .attr(TABLE, "name")
            .filter(|s| worksheet_name(s))
            .ok_or_else(|| bad("invalid sheet name"))?;
        if !names.insert(name) {
            return Err(bad("duplicate sheet name"));
        }
        let mut rows = Vec::new();
        sheet_rows(&sheet, &mut rows, &mut 0, &mut budget)?;
        sheets.push(OmniValue::Map(vec![
            field_pair("name", text(name)),
            field_pair("rows", OmniValue::Array(rows)),
        ]));
    }
    if sheets.is_empty() {
        return Err(bad("workbook contains no sheets"));
    }
    Ok(OmniValue::Map(vec![field_pair(
        "sheets",
        OmniValue::Array(sheets),
    )]))
}

pub(super) fn count(node: &Element, attr: &str, bound: usize) -> Result<usize, ConvertError> {
    match node.attr(TABLE, attr) {
        None => Ok(1),
        Some(value) => value
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=bound).contains(n))
            .ok_or_else(|| bad(format!("invalid {attr}"))),
    }
}

fn sheet_rows(
    owner: &Element,
    rows: &mut Vec<OmniValue>,
    blanks: &mut usize,
    budget: &mut Budget,
) -> Result<(), ConvertError> {
    for node in owner.children() {
        if node.is(TABLE, "table-row") {
            let repeat = count(&node, "number-rows-repeated", MAX_ROWS)?;
            let row = read_row(&node)?;
            if rows.len() + *blanks + repeat > MAX_ROWS {
                return Err(bad("row limit exceeded"));
            }
            if row.is_empty() {
                *blanks += repeat; // Trailing style-only rows do not inflate the value tree.
                continue;
            }
            let bytes: usize = row.iter().map(text_size).sum();
            budget.cells = accumulate(budget.cells, row.len(), repeat, MAX_CELLS)?;
            budget.text = accumulate(budget.text, bytes, repeat, MAX_EXPANDED_TEXT)?;
            budget.rows += *blanks + repeat;
            if budget.cells > MAX_CELLS
                || budget.text > MAX_EXPANDED_TEXT
                || budget.rows > MAX_CELLS
            {
                return Err(bad("expanded workbook limit exceeded"));
            }
            rows.resize_with(rows.len() + *blanks, || OmniValue::Array(Vec::new()));
            *blanks = 0;
            rows.extend(std::iter::repeat_n(OmniValue::Array(row), repeat));
        } else if node.is(TABLE, "table-rows")
            || node.is(TABLE, "table-header-rows")
            || node.is(TABLE, "table-row-group")
        {
            sheet_rows(&node, rows, blanks, budget)?;
        }
    }
    Ok(())
}

fn read_row(node: &Element) -> Result<Vec<OmniValue>, ConvertError> {
    let mut result = Vec::new();
    let mut blanks = 0;
    let mut bytes = 0;
    for cell in node.children() {
        if !cell.is(TABLE, "table-cell") && !cell.is(TABLE, "covered-table-cell") {
            continue;
        }
        let repeat = count(&cell, "number-columns-repeated", MAX_COLUMNS)?;
        if result.len() + blanks + repeat > MAX_COLUMNS {
            return Err(bad("column limit exceeded"));
        }
        let value = if cell.is(TABLE, "covered-table-cell") {
            OmniValue::Null
        } else {
            read_cell(&cell)?
        };
        if value.is_null() {
            blanks += repeat;
            continue;
        }
        bytes = accumulate(bytes, text_size(&value), repeat, MAX_EXPANDED_TEXT)?;
        if bytes > MAX_EXPANDED_TEXT {
            return Err(bad("expanded row text limit exceeded"));
        }
        result.resize(result.len() + blanks, OmniValue::Null);
        blanks = 0;
        result.extend(std::iter::repeat_n(value, repeat));
    }
    Ok(result)
}

fn accumulate(
    current: usize,
    amount: usize,
    repeat: usize,
    limit: usize,
) -> Result<usize, ConvertError> {
    amount
        .checked_mul(repeat)
        .and_then(|n| current.checked_add(n))
        .filter(|n| *n <= limit)
        .ok_or_else(|| bad("expanded workbook limit exceeded"))
}
