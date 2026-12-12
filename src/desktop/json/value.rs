//! JSON value representation used by the format-specific parser.

/// Format-specific JSON value representation returned by the parser.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JsonValue<'a> {
    /// Null value.
    Null,
    /// Boolean value.
    Bool(bool),
    /// Numeric value.
    Number(f64),
    /// Borrowed string value.
    String(&'a str),
    /// Marker for an array container.
    Array,
    /// Marker for an object container.
    Object,
}

impl<'a> JsonValue<'a> {
    /// Returns `true` when the value represents a JSON object.
    pub const fn is_object(&self) -> bool {
        matches!(self, JsonValue::Object)
    }

    /// Returns `true` when the value represents a JSON array.
    pub const fn is_array(&self) -> bool {
        matches!(self, JsonValue::Array)
    }

    /// Borrows the underlying string when the value is `String`.
    pub const fn as_str(&self) -> Option<&str> {
        match self {
            JsonValue::String(v) => Some(v),
            _ => None,
        }
    }

    /// Returns the contained boolean when the value is `Bool`.
    pub const fn as_bool(&self) -> Option<bool> {
        match self {
            JsonValue::Bool(v) => Some(*v),
            _ => None,
        }
    }

    /// Returns the contained number when the value is `Number`.
    pub const fn as_number(&self) -> Option<f64> {
        match self {
            JsonValue::Number(v) => Some(*v),
            _ => None,
        }
    }
}
