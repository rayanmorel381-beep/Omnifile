use super::{
    cell::{coordinate, read_cell, text_bytes},
    text::rich_text,
    value::{
        MAX_CELLS, MAX_COL, MAX_PART_BYTES, MAX_ROW, SPREADSHEET_NS, attr, bad, child, children,
        expect, tag,
    },
};
use crate::core::omni::{errors::ConvertError, value::OmniValue as Value};

pub(super) fn shared_strings(xml: &Value) -> Result<Vec<String>, ConvertError> {
    expect(xml, "sst", SPREADSHEET_NS)?;
    let mut strings = Vec::new();
    for node in children(xml).filter(|n| tag(n) == "si") {
        if strings.len() == MAX_CELLS {
            return Err(bad("too many shared strings"));
        }
        strings.push(rich_text(node)?);
    }
    Ok(strings)
}

fn spend(used: &mut usize, amount: usize, limit: usize) -> Result<(), ConvertError> {
    *used = used
        .checked_add(amount)
        .filter(|v| *v <= limit)
        .ok_or_else(|| bad("expanded workbook exceeds its cell or text budget"))?;
    Ok(())
}

pub(super) fn rows(
    xml: &Value,
    strings: &[String],
    used: &mut usize,
    used_text: &mut usize,
) -> Result<Vec<Value>, ConvertError> {
    expect(xml, "worksheet", SPREADSHEET_NS)?;
    let data = child(xml, "sheetData").ok_or_else(|| bad("missing sheet data"))?;
    let mut out = Vec::new();
    for row in children(data).filter(|n| tag(n) == "row") {
        let r = match attr(row, "r") {
            Some(raw) => raw
                .parse()
                .ok()
                .filter(|r| *r > 0 && *r <= MAX_ROW)
                .ok_or_else(|| bad("invalid row index"))?,
            None => out.len() + 1,
        };
        if r <= out.len() || r > MAX_ROW {
            return Err(bad("unordered or duplicate row"));
        }
        spend(used, r - out.len(), MAX_CELLS)?;
        out.resize_with(r - 1, || Value::Array(Vec::new()));
        let mut cells = Vec::new();
        for c in children(row).filter(|n| tag(n) == "c") {
            let col = match attr(c, "r") {
                Some(raw) => {
                    let (row, col) = coordinate(raw).ok_or_else(|| bad("invalid cell address"))?;
                    if row != r {
                        return Err(bad("cell address does not match its row"));
                    }
                    col
                }
                None => cells.len() + 1,
            };
            if col <= cells.len() || col > MAX_COL {
                return Err(bad("unordered or duplicate cell"));
            }
            spend(used, col - cells.len(), MAX_CELLS)?;
            cells.resize(col - 1, Value::Null);
            let value = read_cell(c, strings, used_text, MAX_PART_BYTES)?;
            let accounted = text_bytes(&value);
            spend(used_text, accounted, MAX_PART_BYTES)?;
            cells.push(value);
        }
        out.push(Value::Array(cells));
    }
    Ok(out)
}
