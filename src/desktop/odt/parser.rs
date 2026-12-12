use crate::{
    core::omni::{errors::ConvertError, value::OmniValue},
    desktop::{
        xml::parser::parse_package_xml,
        zip::{Compression, ZipArchive},
    },
};

use super::{
    value::{MIME, bad},
    xml::{attr, child, children, normalize, tag},
};

const MAX_XML: usize = 12 * 1024 * 1024;

pub(super) fn document(input: &[u8]) -> Result<(OmniValue, Option<OmniValue>), ConvertError> {
    if input.len() > 64 * 1024 * 1024 {
        return Err(bad("package exceeds 64 MiB"));
    }
    let archive = ZipArchive::open(input)?;
    let mime = archive
        .entries()
        .iter()
        .find(|entry| entry.name == "mimetype")
        .ok_or_else(|| bad("mimetype entry is missing"))?;
    if mime.compression != Compression::Stored || archive.read("mimetype", 128)? != MIME.as_bytes()
    {
        return Err(bad("archive has the wrong mimetype"));
    }
    let manifest = read_xml(&archive, "META-INF/manifest.xml", 1024 * 1024)?;
    validate_manifest(&manifest)?;
    let document = read_xml(&archive, "content.xml", MAX_XML)?;
    if tag(&document) != "office:document-content" || body(&document).is_none() {
        return Err(bad("content.xml is not an ODF text document"));
    }
    let styles = if archive
        .entries()
        .iter()
        .any(|entry| entry.name == "styles.xml")
    {
        let styles = read_xml(&archive, "styles.xml", 2 * 1024 * 1024)?;
        if tag(&styles) != "office:document-styles" {
            return Err(bad("styles.xml has an invalid document root"));
        }
        Some(styles)
    } else {
        None
    };
    Ok((document, styles))
}

pub(super) fn body(document: &OmniValue) -> Option<&OmniValue> {
    child(child(document, "office:body")?, "office:text")
}

fn read_xml(archive: &ZipArchive<'_>, name: &str, limit: usize) -> Result<OmniValue, ConvertError> {
    let bytes = archive.read(name, limit)?;
    let mut node = parse_package_xml(&bytes)?;
    normalize(&mut node);
    Ok(node)
}

fn validate_manifest(manifest: &OmniValue) -> Result<(), ConvertError> {
    if tag(manifest) != "manifest:manifest" {
        return Err(bad("invalid package manifest"));
    }
    let (mut root, mut content) = (0, 0);
    for entry in children(manifest)
        .iter()
        .filter(|node| tag(node) == "manifest:file-entry")
    {
        let kind = attr(entry, "manifest:media-type");
        match attr(entry, "manifest:full-path") {
            Some("/") if kind == Some(MIME) => root += 1,
            Some("/") => return Err(bad("manifest has the wrong document type")),
            Some("content.xml") => {
                content += 1;
                if child(entry, "manifest:encryption-data").is_some() {
                    return Err(bad("encrypted content is not supported"));
                }
            }
            _ => {}
        }
    }
    if root != 1 || content != 1 {
        return Err(bad(
            "manifest must declare the document and content.xml once",
        ));
    }
    Ok(())
}
