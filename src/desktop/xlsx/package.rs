use super::value::{MAX_EXPANDED_BYTES, MAX_PART_BYTES, attr, bad, children, expect, tag};
use crate::{
    core::omni::{errors::ConvertError, value::OmniValue as Value},
    desktop::{xml::parser::parse_package_xml, zip::ZipArchive},
};

pub(super) struct Package<'a> {
    archive: ZipArchive<'a>,
    used: usize,
}

pub(super) struct Relationship {
    pub id: String,
    pub kind: String,
    pub target: String,
    pub external: bool,
}

impl<'a> Package<'a> {
    pub fn open(input: &'a [u8]) -> Result<Self, ConvertError> {
        Ok(Self {
            archive: ZipArchive::open(input)?,
            used: 0,
        })
    }

    pub fn xml(&mut self, path: &str) -> Result<Value, ConvertError> {
        let bytes = self
            .archive
            .read(path, MAX_PART_BYTES.min(MAX_EXPANDED_BYTES - self.used))?;
        self.used += bytes.len();
        parse_package_xml(&bytes)
    }

    pub fn require_workbook_type(&mut self, part: &str) -> Result<(), ConvertError> {
        let xml = self.xml("[Content_Types].xml")?;
        expect(
            &xml,
            "Types",
            &[
                "http://schemas.openxmlformats.org/package/2006/content-types",
                "http://purl.oclc.org/ooxml/package/content-types",
            ],
        )?;
        let absolute = format!("/{part}");
        let mut overrides = children(&xml)
            .filter(|n| tag(n) == "Override" && attr(n, "PartName") == Some(&absolute));
        let extension = part.rsplit_once('.').map(|(_, ext)| ext);
        let mime = if let Some(overridden) = overrides.next() {
            if overrides.next().is_some() {
                return Err(bad("ambiguous workbook content type"));
            }
            attr(overridden, "ContentType")
        } else {
            children(&xml)
                .find(|n| {
                    tag(n) == "Default" && extension.is_some() && attr(n, "Extension") == extension
                })
                .and_then(|n| attr(n, "ContentType"))
        };
        if mime
            != Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml")
        {
            return Err(bad("package does not declare an XLSX workbook"));
        }
        Ok(())
    }

    pub fn relationships(&mut self, part: &str) -> Result<Vec<Relationship>, ConvertError> {
        let file = if part.is_empty() {
            "_rels/.rels".to_owned()
        } else if let Some((parent, name)) = part.rsplit_once('/') {
            format!("{parent}/_rels/{name}.rels")
        } else {
            format!("_rels/{part}.rels")
        };
        let xml = self.xml(&file)?;
        expect(
            &xml,
            "Relationships",
            &[
                "http://schemas.openxmlformats.org/package/2006/relationships",
                "http://purl.oclc.org/ooxml/package/relationships",
            ],
        )?;
        let mut result = Vec::new();
        let mut ids = std::collections::BTreeSet::new();
        for r in children(&xml).filter(|n| tag(n) == "Relationship") {
            let id = attr(r, "Id").ok_or_else(|| bad("relationship without ID"))?;
            if !ids.insert(id) || result.len() >= 4096 {
                return Err(bad("duplicate or excessive relationships"));
            }
            result.push(Relationship {
                id: id.into(),
                kind: attr(r, "Type")
                    .ok_or_else(|| bad("missing relationship type"))?
                    .into(),
                target: attr(r, "Target")
                    .ok_or_else(|| bad("missing relationship target"))?
                    .into(),
                external: attr(r, "TargetMode") == Some("External"),
            });
        }
        Ok(result)
    }
}

impl Relationship {
    pub fn is(&self, name: &str) -> bool {
        [
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/",
            "http://purl.oclc.org/ooxml/officeDocument/relationships/",
        ]
        .iter()
        .any(|prefix| self.kind.strip_prefix(prefix) == Some(name))
    }

    pub fn part(&self, source: &str) -> Result<String, ConvertError> {
        let target = &self.target;
        if self.external
            || target.is_empty()
            || target.contains([':', '\\', '?', '#'])
            || target.chars().any(char::is_control)
            || target.starts_with("//")
        {
            return Err(bad("unsupported external or invalid part reference"));
        }
        let source_folder = source.rsplit_once('/').map_or("", |(parent, _)| parent);
        let mut parts = if target.starts_with('/') || source_folder.is_empty() {
            Vec::new()
        } else {
            source_folder.split('/').collect::<Vec<_>>()
        };
        for segment in target.trim_start_matches('/').split('/') {
            match segment {
                "." => {}
                ".." => {
                    parts.pop().ok_or_else(|| bad("part outside package"))?;
                }
                "" => return Err(bad("empty part name segment")),
                other => parts.push(other),
            }
        }
        if parts.is_empty() {
            return Err(bad("empty part name"));
        }
        Ok(parts.join("/"))
    }
}
