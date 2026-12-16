use super::registry::{FontKind, FontResource};

pub(crate) fn resource(name: &str, family: &str, bold: bool, italic: bool) -> FontResource {
    FontResource {
        name: name.to_owned(),
        family: family.to_owned(),
        kind: FontKind::TrueType,
        bold,
        italic,
    }
}
