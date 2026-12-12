use super::value::field;
use crate::api::OmniValue;
use std::collections::BTreeMap;

pub(super) const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";
pub(super) const TABLE: &str = "urn:oasis:names:tc:opendocument:xmlns:table:1.0";
pub(super) const TEXT: &str = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";
pub(super) const MANIFEST: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";
pub(super) const OF: &str = "urn:oasis:names:tc:opendocument:xmlns:of:1.2";
pub(super) const OOOC: &str = "http://openoffice.org/2004/calc";

/// A view over the shared XML tree with the element's local namespace bindings.
#[derive(Clone)]
pub(super) struct Element<'a> {
    node: &'a OmniValue,
    prefixes: BTreeMap<&'a str, &'a str>,
}

impl<'a> Element<'a> {
    pub(super) fn root(node: &'a OmniValue) -> Option<Self> {
        Self::new(node, BTreeMap::new())
    }

    fn new(node: &'a OmniValue, mut prefixes: BTreeMap<&'a str, &'a str>) -> Option<Self> {
        field(node, "@tag")?.as_str()?;
        if let Some(attrs) = field(node, "@attrs").and_then(OmniValue::as_map) {
            for (key, value) in attrs {
                if let Some(prefix) = key
                    .strip_prefix("xmlns:")
                    .or_else(|| (key == "xmlns").then_some(""))
                {
                    if let Some(uri) = value.as_str() {
                        prefixes.insert(prefix, uri);
                    }
                }
            }
        }
        Some(Self { node, prefixes })
    }

    pub(super) fn namespace(&self, prefix: &str) -> Option<&'a str> {
        self.prefixes.get(prefix).copied()
    }

    pub(super) fn is(&self, ns: &str, name: &str) -> bool {
        field(self.node, "@tag")
            .and_then(OmniValue::as_str)
            .is_some_and(|tag| self.matches(tag, ns, name, true))
    }

    pub(super) fn attr(&self, ns: &str, name: &str) -> Option<&'a str> {
        field(self.node, "@attrs")?
            .as_map()?
            .iter()
            .find(|(key, _)| self.matches(key, ns, name, false))?
            .1
            .as_str()
    }

    fn matches(&self, qname: &str, ns: &str, name: &str, element: bool) -> bool {
        match qname.split_once(':') {
            Some((prefix, local)) => local == name && self.namespace(prefix) == Some(ns),
            None => qname == name && element && self.namespace("") == Some(ns),
        }
    }

    pub(super) fn raw_children(&self) -> &'a [OmniValue] {
        field(self.node, "@children")
            .and_then(OmniValue::as_array)
            .unwrap_or_default()
    }

    pub(super) fn element(&self, node: &'a OmniValue) -> Option<Self> {
        Self::new(node, self.prefixes.clone())
    }

    pub(super) fn children(&self) -> impl Iterator<Item = Self> + '_ {
        self.raw_children().iter().filter_map(|n| self.element(n))
    }
}
