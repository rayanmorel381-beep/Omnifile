use crate::core::omni::{errors::ConvertError, value::OmniValue};

use super::{
    inline::runs,
    styles::Styles,
    value::{Budget, MAX_COLS, MAX_ROWS, bad, repeat},
    xml::{attr, children, tag},
};

pub(super) fn rows(
    node: &OmniValue,
    styles: &Styles,
    budget: &mut Budget,
) -> Result<Vec<Vec<String>>, ConvertError> {
    let mut rows = Vec::new();
    collect(node, styles, budget, &mut rows)?;
    Ok(rows)
}

fn collect(
    node: &OmniValue,
    styles: &Styles,
    budget: &mut Budget,
    rows: &mut Vec<Vec<String>>,
) -> Result<(), ConvertError> {
    for node in children(node) {
        match tag(node) {
            "table:table-row" => {
                let count = repeat(attr(node, "table:number-rows-repeated"), MAX_ROWS)?;
                if rows.len() + count > MAX_ROWS {
                    return Err(bad("table has too many rows"));
                }
                let row = cells(node, styles, budget, count)?;
                let width_bytes: usize = row.iter().map(String::len).sum();
                budget.text(width_bytes.saturating_mul(count - 1))?;
                rows.extend(std::iter::repeat_n(row, count));
            }
            "table:table-rows" | "table:table-header-rows" | "table:table-row-group" => {
                collect(node, styles, budget, rows)?;
            }
            _ => {}
        }
    }
    Ok(())
}

fn cells(
    row: &OmniValue,
    styles: &Styles,
    budget: &mut Budget,
    row_count: usize,
) -> Result<Vec<String>, ConvertError> {
    let mut cells = Vec::new();
    for cell in children(row) {
        let kind = tag(cell);
        if !matches!(kind, "table:table-cell" | "table:covered-table-cell") {
            continue;
        }
        let repeats = repeat(attr(cell, "table:number-columns-repeated"), MAX_COLS)?;
        if cells.len() + repeats > MAX_COLS {
            return Err(bad("table has too many columns"));
        }
        budget.cells(repeats * row_count)?;
        let mut text = String::new();
        if kind == "table:table-cell" {
            for (i, p) in children(cell)
                .iter()
                .filter(|node| matches!(tag(node), "text:p" | "text:h"))
                .enumerate()
            {
                if i > 0 {
                    budget.text(1)?;
                    text.push('\n');
                }
                for run in runs(p, styles, budget)? {
                    text.push_str(&run.text);
                }
            }
        }
        budget.text(text.len().saturating_mul(repeats - 1))?;
        cells.extend(std::iter::repeat_n(text, repeats));
    }
    Ok(cells)
}
