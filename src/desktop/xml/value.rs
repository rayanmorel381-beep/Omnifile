#[derive(Clone, Copy, Debug, PartialEq)]
pub enum XmlValue<'a> {
    Document,
    Element,
    Text(&'a str),
    Comment,
    Cdata(&'a str),
    ProcessingInstruction,
}

impl<'a> XmlValue<'a> {
    pub const fn is_document(&self) -> bool {
        matches!(self, XmlValue::Document)
    }

    pub const fn is_element(&self) -> bool {
        matches!(self, XmlValue::Element)
    }

    pub const fn is_comment(&self) -> bool {
        matches!(self, XmlValue::Comment)
    }

    pub const fn as_text(&self) -> Option<&str> {
        match self {
            XmlValue::Text(s) => Some(s),
            _ => None,
        }
    }

    pub const fn as_cdata(&self) -> Option<&str> {
        match self {
            XmlValue::Cdata(s) => Some(s),
            _ => None,
        }
    }
}
