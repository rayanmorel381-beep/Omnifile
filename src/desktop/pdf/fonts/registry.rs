use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FontKind {
    Type1,
    Type3,
    TrueType,
    Type0,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FontResource {
    pub name: String,
    pub family: String,
    pub kind: FontKind,
    pub bold: bool,
    pub italic: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct FontRegistry {
    fonts: BTreeMap<String, FontResource>,
}

impl FontRegistry {
    pub(crate) fn register(&mut self, resource: FontResource) -> String {
        let name = resource.name.clone();
        self.fonts.entry(name.clone()).or_insert(resource);
        name
    }
    pub(crate) fn get(&self, name: &str) -> Option<&FontResource> {
        self.fonts.get(name)
    }
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&String, &FontResource)> {
        self.fonts.iter()
    }
    pub(crate) fn len(&self) -> usize {
        self.fonts.len()
    }
}
