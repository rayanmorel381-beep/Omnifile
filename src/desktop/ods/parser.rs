use super::{
    reader,
    value::{MIME, XML_LIMIT, bad},
    xml::{Element, MANIFEST, OFFICE},
};
use crate::{
    api::{ConvertError, OmniValue},
    desktop::{xml::parser::parse_package_xml, zip::ZipArchive},
};

/// Reads an OpenDocument Spreadsheet without extracting files to disk.
pub(crate) fn read(input: &[u8]) -> Result<OmniValue, ConvertError> {
    let archive = ZipArchive::open(input)?;
    if archive.read("mimetype", 128)? != MIME.as_bytes() {
        return Err(bad("incorrect package media type"));
    }
    let manifest = archive.read("META-INF/manifest.xml", 1024 * 1024)?;
    validate_manifest(&parse_package_xml(&manifest)?)?;
    let content = archive.read("content.xml", XML_LIMIT)?;
    let document = parse_package_xml(&content)?;
    let root = Element::root(&document).ok_or_else(|| bad("missing document-content root"))?;
    if !root.is(OFFICE, "document-content") {
        return Err(bad("invalid document-content root"));
    }
    let body = root
        .children()
        .find(|node| node.is(OFFICE, "body"))
        .ok_or_else(|| bad("missing document body"))?;
    let spreadsheet = body
        .children()
        .find(|node| node.is(OFFICE, "spreadsheet"))
        .ok_or_else(|| bad("missing spreadsheet body"))?;
    reader::workbook(&spreadsheet)
}

fn validate_manifest(manifest: &OmniValue) -> Result<(), ConvertError> {
    let root = Element::root(manifest).ok_or_else(|| bad("missing manifest root"))?;
    if !root.is(MANIFEST, "manifest") {
        return Err(bad("invalid manifest root"));
    }
    let mut media = None;
    let mut content = false;
    for entry in root.children().filter(|n| n.is(MANIFEST, "file-entry")) {
        match entry.attr(MANIFEST, "full-path") {
            Some("/") if media.is_none() => media = entry.attr(MANIFEST, "media-type"),
            Some("/") => return Err(bad("duplicate root manifest entry")),
            Some("content.xml") if !content => {
                if entry.children().any(|n| n.is(MANIFEST, "encryption-data")) {
                    return Err(bad("encrypted spreadsheets are unsupported"));
                }
                content = true;
            }
            Some("content.xml") => return Err(bad("duplicate content manifest entry")),
            _ => {}
        }
    }
    if media != Some(MIME) || !content {
        return Err(bad(
            "manifest does not declare this spreadsheet and its content",
        ));
    }
    Ok(())
}
