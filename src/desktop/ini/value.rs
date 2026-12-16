#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IniValue<'a> {
    Section(&'a str),
    Entry {
        key: &'a str,
        value: &'a str,
    },
}

impl<'a> IniValue<'a> {
    pub const fn as_section(&self) -> Option<&str> {
        match self {
            IniValue::Section(s) => Some(s),
            _ => None,
        }
    }

    pub const fn as_entry(&self) -> Option<(&str, &str)> {
        match self {
            IniValue::Entry { key, value } => Some((key, value)),
            _ => None,
        }
    }

    pub const fn is_section(&self) -> bool {
        matches!(self, IniValue::Section(_))
    }

    pub const fn is_entry(&self) -> bool {
        matches!(self, IniValue::Entry { .. })
    }
}
