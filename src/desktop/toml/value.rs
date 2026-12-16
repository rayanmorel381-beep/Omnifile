#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TomlValue<'a> {
    String(&'a str),
    Integer(i64),
    Float(f64),
    Bool(bool),
    Array,
    Table,
    InlineTable,
}

impl<'a> TomlValue<'a> {
    pub const fn as_str(&self) -> Option<&str> {
        match self {
            TomlValue::String(s) => Some(s),
            _ => None,
        }
    }

    pub const fn as_integer(&self) -> Option<i64> {
        match self {
            TomlValue::Integer(n) => Some(*n),
            _ => None,
        }
    }

    pub const fn as_float(&self) -> Option<f64> {
        match self {
            TomlValue::Float(f) => Some(*f),
            _ => None,
        }
    }

    pub const fn as_bool(&self) -> Option<bool> {
        match self {
            TomlValue::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub const fn is_array(&self) -> bool {
        matches!(self, TomlValue::Array)
    }

    pub const fn is_table(&self) -> bool {
        matches!(self, TomlValue::Table | TomlValue::InlineTable)
    }
}
