use crate::{
    api::{ConvertError, OmniValue},
    desktop::{xml::parser::parse_package_xml, zip::ZipArchive},
};

use super::{
    reader::read_body,
    value::{MAX_XML, invalid},
    xml::{Word, attr, children, local, root_ns},
};

const REL_NS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const TYPE_NS: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
const MAIN_KIND: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml";
const STYLES_KIND: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml";

pub(crate) fn read(input: &[u8]) -> Result<OmniValue, ConvertError> {
    let zip = ZipArchive::open(input)?;
    let rels = parse_package_xml(&zip.read("_rels/.rels", MAX_XML)?)?;
    let types = parse_package_xml(&zip.read("[Content_Types].xml", MAX_XML)?)?;
    if local(&rels) != "Relationships"
        || root_ns(&rels) != Some(REL_NS)
        || local(&types) != "Types"
        || root_ns(&types) != Some(TYPE_NS)
    {
        return Err(invalid("invalid package relationships or content types"));
    }
    let mut office = children(&rels).iter().filter(|n| local(n) == "Relationship" &&
        matches!(attr(n, "Type"), Some(
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument"
            | "http://purl.oclc.org/ooxml/officeDocument/relationships/officeDocument"
        )));
    let rel = office
        .next()
        .ok_or_else(|| invalid("missing main document relationship"))?;
    if office.next().is_some() || !matches!(attr(rel, "TargetMode"), None | Some("Internal")) {
        return Err(invalid("ambiguous or external main document relationship"));
    }
    let part =
        part_path(attr(rel, "Target").ok_or_else(|| invalid("missing relationship target"))?)?;
    if !has_main_content_type(&types, part) {
        return Err(invalid("main part is not DOCX WordprocessingML"));
    }
    let contents = parse_package_xml(&zip.read(part, MAX_XML)?)?;
    let word =
        Word::from_root(&contents).ok_or_else(|| invalid("unknown WordprocessingML namespace"))?;
    if word.name(&contents) != Some("document") {
        return Err(invalid("missing WordprocessingML document root"));
    }
    let body = word
        .child(&contents, "body")
        .ok_or_else(|| invalid("missing WordprocessingML body"))?;
    let style_names = read_styles(&zip, &types)?;
    read_body(&word, body, &style_names)
}

fn part_path(raw: &str) -> Result<&str, ConvertError> {
    let path = raw.strip_prefix('/').unwrap_or(raw);
    if path.is_empty()
        || path.contains(['\\', ':', '?', '#', '%', '\0'])
        || path.split('/').any(|p| matches!(p, "." | ".." | ""))
    {
        return Err(invalid("unsupported package part name"));
    }
    Ok(path)
}

fn has_main_content_type(types: &OmniValue, part: &str) -> bool {
    let mut overrides = children(types).iter().filter(|n| {
        local(n) == "Override"
            && attr(n, "PartName").and_then(|path| part_path(path).ok()) == Some(part)
    });
    match overrides.next() {
        Some(n) => attr(n, "ContentType") == Some(MAIN_KIND) && overrides.next().is_none(),
        None => {
            let Some((_, ext)) = part.rsplit_once('.') else {
                return false;
            };
            children(types).iter().any(|n| {
                local(n) == "Default"
                    && attr(n, "Extension").is_some_and(|s| s.eq_ignore_ascii_case(ext))
                    && attr(n, "ContentType") == Some(MAIN_KIND)
            })
        }
    }
}

fn read_styles(
    zip: &ZipArchive<'_>,
    types: &OmniValue,
) -> Result<Vec<(String, i64)>, ConvertError> {
    let Some(part) = children(types).iter().find_map(|n| {
        (local(n) == "Override" && attr(n, "ContentType") == Some(STYLES_KIND))
            .then(|| attr(n, "PartName"))
            .flatten()
    }) else {
        return Ok(Vec::new());
    };
    let root = parse_package_xml(&zip.read(part_path(part)?, MAX_XML)?)?;
    let word = Word::from_root(&root).ok_or_else(|| invalid("invalid styles namespace"))?;
    let mut levels = Vec::new();
    for node in children(&root) {
        if word.name(node) != Some("style") || word.attr(node, "type") != Some("paragraph") {
            continue;
        }
        let Some(id) = word.attr(node, "styleId") else {
            continue;
        };
        let level = word
            .child(node, "pPr")
            .and_then(|p| word.child(p, "outlineLvl"))
            .and_then(|p| word.attr(p, "val"))
            .and_then(|v| v.parse::<i64>().ok())
            .filter(|level| (0..9).contains(level))
            .map(|level| level + 1);
        if let Some(level) = level {
            levels.push((id.to_owned(), level));
        }
    }
    Ok(levels)
}
