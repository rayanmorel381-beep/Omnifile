//! YAML value representation used by the format-specific parser.

/// Format-specific YAML value representation used by the parser.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum YamlValue<'a> {
    /// Null scalar.
    Null,
    /// Boolean scalar.
    Bool(bool),
    /// Numeric scalar.
    Number(f64),
    /// Borrowed string scalar.
    String(&'a str),
    /// Marker for a sequence container.
    Sequence,
    /// Marker for a mapping container.
    Mapping,
}

impl<'a> YamlValue<'a> {
    /// Returns `true` when the value represents a mapping.
    pub const fn is_mapping(&self) -> bool {
        matches!(self, YamlValue::Mapping)
    }

    /// Returns `true` when the value represents a sequence.
    pub const fn is_sequence(&self) -> bool {
        matches!(self, YamlValue::Sequence)
    }

    /// Borrows the underlying string when the value is `String`.
    pub const fn as_str(&self) -> Option<&str> {
        match self {
            YamlValue::String(v) => Some(v),
            _ => None,
        }
    }

    /// Returns the contained boolean when the value is `Bool`.
    pub const fn as_bool(&self) -> Option<bool> {
        match self {
            YamlValue::Bool(v) => Some(*v),
            _ => None,
        }
    }

    /// Returns the contained numeric value when the value is `Number`.
    pub const fn as_number(&self) -> Option<f64> {
        match self {
            YamlValue::Number(v) => Some(*v),
            _ => None,
        }
    }
}
