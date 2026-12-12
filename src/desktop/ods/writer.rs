use super::{
    encode::{attr, cell},
    input::sheets,
    value::{MAX_CELLS, MAX_COLUMNS, MIME, XML_LIMIT, bad, text},
    xml::{MANIFEST, OF, OFFICE, OOOC, TABLE, TEXT},
};
use crate::{
    api::{ConvertError, OmniValue},
    desktop::zip::write_stored_zip,
};

const STYLE: &str = "urn:oasis:names:tc:opendocument:xmlns:style:1.0";
const NUMBER: &str = "urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0";
const CELL_STYLES: &str = r#"<office:automatic-styles>
 <number:boolean-style style:name="odBool"><number:boolean/></number:boolean-style>
 <number:date-style style:name="odDate"><number:year number:style="long"/><number:text>-</number:text><number:month number:style="long"/><number:text>-</number:text><number:day number:style="long"/></number:date-style>
 <number:time-style style:name="odTime" number:truncate-on-overflow="false"><number:hours number:style="long"/><number:text>:</number:text><number:minutes number:style="long"/><number:text>:</number:text><number:seconds number:style="long"/></number:time-style>
 <number:percentage-style style:name="odPercent"><number:number number:decimal-places="2" number:min-integer-digits="1"/><number:text>%</number:text></number:percentage-style>
 <style:style style:name="odsBool" style:family="table-cell" style:data-style-name="odBool"/>
 <style:style style:name="odsDate" style:family="table-cell" style:data-style-name="odDate"/>
 <style:style style:name="odsTime" style:family="table-cell" style:data-style-name="odTime"/>
 <style:style style:name="odsPercent" style:family="table-cell" style:data-style-name="odPercent"/>
</office:automatic-styles>"#;

/// Serializes a workbook into a standard OpenDocument Spreadsheet ZIP package.
pub(crate) fn write(value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    let sheets = sheets(value)?;
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>         <office:document-content xmlns:office=\"{OFFICE}\" xmlns:table=\"{TABLE}\"          xmlns:text=\"{TEXT}\" xmlns:of=\"{OF}\" xmlns:oooc=\"{OOOC}\" xmlns:style=\"{STYLE}\" xmlns:number=\"{NUMBER}\" office:version=\"1.3\">         {CELL_STYLES}<office:body><office:spreadsheet>"
    );
    let mut budget = 0;
    for sheet in sheets {
        xml.push_str("<table:table");
        attr(&mut xml, "table:name", sheet.name)?;
        xml.push('>');
        if let Some(headers) = sheet.headers {
            if headers.len() > MAX_COLUMNS {
                return Err(bad("column limit exceeded"));
            }
            row(
                &mut xml,
                &headers.iter().map(text).collect::<Vec<_>>(),
                &mut budget,
            )?;
        }
        let mut seen = 0;
        sheet.rows.visit(|cells| {
            seen += 1;
            row(&mut xml, cells, &mut budget)
        })?;
        if seen == 0 && sheet.headers.is_none() {
            row(&mut xml, &[], &mut budget)?;
        }
        xml.push_str("</table:table>");
    }
    xml.push_str("</office:spreadsheet></office:body></office:document-content>");
    if xml.len() > XML_LIMIT {
        return Err(bad("content XML limit exceeded"));
    }
    crate::desktop::xml::validate_xml(xml.as_bytes()).map_err(|error| {
        bad(format!(
            "output XML exceeds supported limits: {:?}",
            error.kind
        ))
    })?;
    let manifest = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>         <manifest:manifest xmlns:manifest=\"{MANIFEST}\" manifest:version=\"1.3\">         <manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{MIME}\" manifest:version=\"1.3\"/>         <manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/>         </manifest:manifest>"
    );
    write_stored_zip(&[
        ("mimetype", MIME.as_bytes()),
        ("content.xml", xml.as_bytes()),
        ("META-INF/manifest.xml", manifest.as_bytes()),
    ])
    .map_err(Into::into)
}

fn row(xml: &mut String, cells: &[OmniValue], budget: &mut usize) -> Result<(), ConvertError> {
    *budget += cells.len().max(1);
    if cells.len() > MAX_COLUMNS || *budget > MAX_CELLS {
        return Err(bad("expanded workbook limit exceeded"));
    }
    xml.push_str("<table:table-row>");
    if cells.is_empty() {
        xml.push_str("<table:table-cell/>");
    }
    for value in cells {
        cell(value, xml)?;
        if xml.len() > XML_LIMIT {
            return Err(bad("content XML limit exceeded"));
        }
    }
    xml.push_str("</table:table-row>");
    Ok(())
}
