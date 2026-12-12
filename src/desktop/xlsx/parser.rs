use super::{
    package::Package,
    reader,
    text::decode,
    value::{
        MAX_CELLS, MAX_SHEETS, SPREADSHEET_NS, attr, attr_local, bad, child, children, expect,
        object, tag,
    },
};
use crate::core::omni::{errors::ConvertError, value::OmniValue as Value};
use std::collections::BTreeSet;

/// Reads worksheet cells in workbook order without evaluating formulas.
pub(crate) fn read(input: &[u8]) -> Result<Value, ConvertError> {
    let mut package = Package::open(input)?;
    let root_rels = package.relationships("")?;
    let mut main = root_rels.iter().filter(|r| r.is("officeDocument"));
    let workbook_path = main
        .next()
        .ok_or_else(|| bad("missing workbook relationship"))?
        .part("")?;
    if main.next().is_some() {
        return Err(bad("ambiguous workbook part"));
    }
    package.require_workbook_type(&workbook_path)?;
    let workbook = package.xml(&workbook_path)?;
    expect(&workbook, "workbook", SPREADSHEET_NS)?;
    let rels = package.relationships(&workbook_path)?;

    let mut shared = rels.iter().filter(|r| r.is("sharedStrings"));
    let strings = match shared.next() {
        Some(rel) => reader::shared_strings(&package.xml(&rel.part(&workbook_path)?)?)?,
        None => Vec::new(),
    };
    if shared.next().is_some() {
        return Err(bad("ambiguous shared-string table"));
    }

    let sheet_list = child(&workbook, "sheets").ok_or_else(|| bad("missing sheet list"))?;
    let mut sheets = Vec::new();
    let mut seen_names = BTreeSet::new();
    let mut used_cells = 0;
    let mut used_text = 0;
    for sheet in children(sheet_list).filter(|n| tag(n) == "sheet") {
        if sheets.len() >= MAX_SHEETS {
            return Err(bad("too many worksheets"));
        }
        let name = decode(attr(sheet, "name").ok_or_else(|| bad("worksheet has no name"))?)?;
        if !seen_names.insert(name.to_lowercase()) || name.is_empty() {
            return Err(bad("invalid or duplicate worksheet name"));
        }
        let id = attr_local(sheet, "id").ok_or_else(|| bad("worksheet has no relationship ID"))?;
        let rel = rels
            .iter()
            .find(|r| r.id == id)
            .ok_or_else(|| bad("unresolved worksheet relationship"))?;
        if !rel.is("worksheet") {
            return Err(bad("the workbook includes a non-worksheet sheet"));
        }
        let xml = package.xml(&rel.part(&workbook_path)?)?;
        let rows = reader::rows(&xml, &strings, &mut used_cells, &mut used_text)?;
        if used_cells > MAX_CELLS {
            return Err(bad("too many expanded cells"));
        }
        sheets.push(object([
            ("name", Value::String(name)),
            ("rows", Value::Array(rows)),
        ]));
    }
    if sheets.is_empty() {
        return Err(bad("empty workbook"));
    }
    Ok(object([("sheets", Value::Array(sheets))]))
}
