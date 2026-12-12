use std::fmt::Write;

use crate::core::omni::{errors::ConvertError, renderer::compact_string, value::OmniValue};

use super::{
    value::{Budget, MAX_COLS, MAX_ROWS, bad},
    write_text::{check_size, text},
};

pub(super) fn table(
    out: &mut String,
    rows: &[&[OmniValue]],
    ordinal: usize,
    budget: &mut Budget,
) -> Result<(), ConvertError> {
    let count = rows.iter().map(|r| r.len()).max().unwrap_or_default();
    if !(1..=MAX_COLS).contains(&count) || rows.len() > MAX_ROWS {
        return Err(bad("invalid table size"));
    }
    write!(
        out, "<table:table table:name=\"Table{ordinal}\"><table:table-column table:number-columns-repeated=\"{count}\"/>"
    ).expect("writing to a String");
    for row in rows {
        if row.is_empty() {
            return Err(bad("table row cannot be empty"));
        }
        budget.cells(row.len())?;
        out.push_str("<table:table-row>");
        for cell in *row {
            let line = match cell {
                OmniValue::Null => String::new(),
                OmniValue::Array(_) | OmniValue::Map(_) | OmniValue::Table { .. } => {
                    return Err(bad("table cells must be scalar"));
                }
                _ => compact_string(cell),
            };
            budget.text(line.len())?;
            out.push_str("<table:table-cell office:value-type=\"string\"><text:p>");
            text(out, &line)?;
            out.push_str("</text:p></table:table-cell>");
            check_size(out)?;
        }
        out.push_str("</table:table-row>");
    }
    out.push_str("</table:table>");
    check_size(out)
}
