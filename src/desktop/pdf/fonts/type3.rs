use super::registry::{FontKind, FontResource};

pub(crate) fn resource(name: &str, family: &str) -> FontResource {
    FontResource {
        name: name.to_owned(),
        family: family.to_owned(),
        kind: FontKind::Type3,
        bold: false,
        italic: false,
    }
}
