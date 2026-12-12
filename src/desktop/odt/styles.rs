use std::collections::BTreeMap;

use crate::core::omni::value::OmniValue;

use super::{
    value::Style,
    xml::{attr, child, children, tag},
};

#[derive(Default, Debug)]
pub(super) struct Styles(BTreeMap<String, Definition>);

#[derive(Default, Debug)]
struct Definition {
    parent: Option<String>,
    bold: Option<bool>,
    italic: Option<bool>,
    underline: Option<bool>,
}

impl Styles {
    pub fn collect(document: &OmniValue, external: Option<&OmniValue>) -> Self {
        let mut styles = Self::default();
        for root in external.into_iter().chain([document]) {
            for group in children(root)
                .iter()
                .filter(|node| matches!(tag(node), "office:styles" | "office:automatic-styles"))
            {
                for node in children(group)
                    .iter()
                    .filter(|node| tag(node) == "style:style")
                {
                    let Some(name) = attr(node, "style:name") else {
                        continue;
                    };
                    if !matches!(attr(node, "style:family"), Some("text" | "paragraph")) {
                        continue;
                    }
                    let mut definition = Definition {
                        parent: attr(node, "style:parent-style-name").map(str::to_owned),
                        ..Definition::default()
                    };
                    if let Some(properties) = child(node, "style:text-properties") {
                        definition.bold = attr(properties, "fo:font-weight")
                            .map(|w| w == "bold" || w.parse::<u16>().is_ok_and(|n| n >= 600));
                        definition.italic = attr(properties, "fo:font-style")
                            .map(|s| matches!(s, "italic" | "oblique"));
                        definition.underline =
                            attr(properties, "style:text-underline-style").map(|s| s != "none");
                    }
                    styles.0.insert(name.into(), definition);
                }
            }
        }
        styles
    }

    pub fn apply(&self, name: Option<&str>, base: Style) -> Style {
        let mut current = name;
        let (mut bold, mut italic, mut underline) = (None, None, None);
        for _ in 0..32 {
            let Some(def) = current.and_then(|n| self.0.get(n)) else {
                break;
            };
            bold = bold.or(def.bold);
            italic = italic.or(def.italic);
            underline = underline.or(def.underline);
            current = def.parent.as_deref();
        }
        Style {
            bold: bold.unwrap_or(base.bold),
            italic: italic.unwrap_or(base.italic),
            underline: underline.unwrap_or(base.underline),
        }
    }
}
