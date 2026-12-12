use crate::api::OmniValue;

pub(super) const WORD: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
pub(super) const STRICT_WORD: &str = "http://purl.oclc.org/ooxml/wordprocessingml/main";

pub(super) fn field<'a>(node: &'a OmniValue, name: &str) -> Option<&'a OmniValue> {
    node.as_map()?
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v)
}

pub(super) fn attr<'a>(node: &'a OmniValue, name: &str) -> Option<&'a str> {
    field(field(node, "@attrs")?, name)?.as_str()
}

pub(super) fn children(node: &OmniValue) -> &[OmniValue] {
    field(node, "@children")
        .and_then(OmniValue::as_array)
        .unwrap_or_default()
}

pub(super) fn qname(name: &str) -> (&str, &str) {
    name.split_once(':').unwrap_or(("", name))
}

pub(super) fn local(node: &OmniValue) -> &str {
    field(node, "@tag")
        .and_then(OmniValue::as_str)
        .map_or("", |name| qname(name).1)
}

fn declared_ns<'a>(node: &'a OmniValue, prefix: &str) -> Option<&'a str> {
    if prefix.is_empty() {
        attr(node, "xmlns")
    } else {
        attr(node, &format!("xmlns:{prefix}"))
    }
}

pub(super) fn root_ns(node: &OmniValue) -> Option<&str> {
    let name = field(node, "@tag")?.as_str()?;
    declared_ns(node, qname(name).0)
}

pub(super) struct Word<'a> {
    root: &'a OmniValue,
    uri: &'a str,
}

impl<'a> Word<'a> {
    pub fn from_root(root: &'a OmniValue) -> Option<Self> {
        let uri = root_ns(root)?;
        matches!(uri, WORD | STRICT_WORD).then_some(Self { root, uri })
    }

    pub fn name<'b>(&self, node: &'b OmniValue) -> Option<&'b str> {
        let name = field(node, "@tag")?.as_str()?;
        let (prefix, local) = qname(name);
        (declared_ns(node, prefix).or_else(|| declared_ns(self.root, prefix))? == self.uri)
            .then_some(local)
    }

    pub fn child<'b>(&self, node: &'b OmniValue, name: &str) -> Option<&'b OmniValue> {
        children(node)
            .iter()
            .find(|node| self.name(node) == Some(name))
    }

    pub fn attr<'b>(&self, node: &'b OmniValue, name: &str) -> Option<&'b str> {
        field(node, "@attrs")?
            .as_map()?
            .iter()
            .find_map(|(key, attr)| {
                let (prefix, local) = qname(key);
                (!prefix.is_empty()
                    && local == name
                    && declared_ns(node, prefix).or_else(|| declared_ns(self.root, prefix))?
                        == self.uri)
                    .then(|| attr.as_str())
                    .flatten()
            })
    }
}
