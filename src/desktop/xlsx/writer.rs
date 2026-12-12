use super::{
    input::sheets,
    sheet_writer::worksheet,
    text::spreadsheet_text,
    value::{MAX_EXPANDED_BYTES, SPREADSHEET_NS, bad},
};
use crate::{
    core::omni::{errors::ConvertError, value::OmniValue},
    desktop::zip::write_stored_zip,
};
use std::fmt::Write as _;

const PACKAGE_REL_NS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const OFFICE_REL_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const CONTENT_NS: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
const MIME_BASE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml";
pub(super) const XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>";

/// Writes a dependency-free XLSX package with one XML part per worksheet.
pub(crate) fn write(value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    let sheets = sheets(value)?;
    let root_rels = format!(
        "{XML}<Relationships xmlns=\"{PACKAGE_REL_NS}\"><Relationship Id=\"rId1\" Type=\"{OFFICE_REL_NS}/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>"
    );
    let mut content = format!(
        "{XML}<Types xmlns=\"{CONTENT_NS}\">\
         <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
         <Override PartName=\"/xl/workbook.xml\" ContentType=\"{MIME_BASE}.sheet.main+xml\"/>"
    );
    let mut workbook = format!(
        "{XML}<workbook xmlns=\"{}\" xmlns:r=\"{OFFICE_REL_NS}\"><sheets>",
        SPREADSHEET_NS[0]
    );
    let mut workbook_rels = format!("{XML}<Relationships xmlns=\"{PACKAGE_REL_NS}\">");
    let mut worksheets = Vec::new();
    let mut bytes = 0usize;
    for (i, sheet) in sheets.iter().enumerate() {
        let n = i + 1;
        write!(content, "<Override PartName=\"/xl/worksheets/sheet{n}.xml\" ContentType=\"{MIME_BASE}.worksheet+xml\"/>").unwrap();
        write!(workbook_rels, "<Relationship Id=\"rId{n}\" Type=\"{OFFICE_REL_NS}/worksheet\" Target=\"worksheets/sheet{n}.xml\"/>").unwrap();
        workbook.push_str("<sheet name=\"");
        spreadsheet_text(&mut workbook, sheet.name);
        write!(workbook, "\" sheetId=\"{n}\" r:id=\"rId{n}\"/>").unwrap();
        let data = worksheet(sheet)?;
        bytes = bytes
            .checked_add(data.len())
            .filter(|v| *v <= MAX_EXPANDED_BYTES - 1024 * 1024)
            .ok_or_else(|| bad("expanded worksheet parts exceed their budget"))?;
        worksheets.push((format!("xl/worksheets/sheet{n}.xml"), data));
    }
    content.push_str("</Types>");
    workbook.push_str("</sheets></workbook>");
    workbook_rels.push_str("</Relationships>");
    let mut files = vec![
        ("[Content_Types].xml", content.as_bytes()),
        ("_rels/.rels", root_rels.as_bytes()),
        ("xl/workbook.xml", workbook.as_bytes()),
        ("xl/_rels/workbook.xml.rels", workbook_rels.as_bytes()),
    ];
    files.extend(
        worksheets
            .iter()
            .map(|(name, data)| (name.as_str(), data.as_bytes())),
    );
    Ok(write_stored_zip(&files)?)
}
