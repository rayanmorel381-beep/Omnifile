use crate::core::omni::errors::{JsonError, JsonErrorKind};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JsonValue<'a> {
    Null,
    Bool(bool),
    Number(f64),
    String(&'a str),
    Array,
    Object,
}

impl<'a> JsonValue<'a> {
    pub const fn is_object(&self) -> bool {
        matches!(self, JsonValue::Object)
    }

    pub const fn is_array(&self) -> bool {
        matches!(self, JsonValue::Array)
    }

    pub const fn as_str(&self) -> Option<&str> {
        match self {
            JsonValue::String(v) => Some(v),
            _ => None,
        }
    }

    pub const fn as_bool(&self) -> Option<bool> {
        match self {
            JsonValue::Bool(v) => Some(*v),
            _ => None,
        }
    }

    pub const fn as_number(&self) -> Option<f64> {
        match self {
            JsonValue::Number(v) => Some(*v),
            _ => None,
        }
    }
}

use super::{document::Value, parser::string::ParsedString};
use crate::core::omni::value::OmniValue;
use std::borrow::Cow;

pub(crate) enum RawValue<'a> {
    Null,
    Bool(bool),
    Number { lexeme: &'a str, offset: usize },
    String(ParsedString<'a>),
    Array(Vec<RawValue<'a>>),
    Object(Vec<(Cow<'a, str>, RawValue<'a>)>),
}

impl<'a> RawValue<'a> {
    pub(super) fn borrowed(self) -> JsonValue<'a> {
        match self {
            Self::Null => JsonValue::Null,
            Self::Bool(value) => JsonValue::Bool(value),
            Self::Number { lexeme, .. } => {
                JsonValue::Number(lexeme.parse::<f64>().unwrap_or(f64::NAN))
            }
            Self::String(value) => JsonValue::String(value.raw),
            Self::Array(_) => JsonValue::Array,
            Self::Object(_) => JsonValue::Object,
        }
    }

    pub(super) fn into_omni(self) -> Result<OmniValue, JsonError> {
        Ok(match self {
            Self::Null => OmniValue::Null,
            Self::Bool(value) => OmniValue::Bool(value),
            Self::Number { lexeme, offset } => {
                if lexeme.contains(['.', 'e', 'E']) {
                    let number = lexeme
                        .parse::<f64>()
                        .ok()
                        .filter(|n| n.is_finite())
                        .ok_or(JsonError::new(JsonErrorKind::InvalidNumber, offset))?;
                    OmniValue::Float(number)
                } else {
                    let number = lexeme
                        .parse::<i64>()
                        .map_err(|_| JsonError::new(JsonErrorKind::InvalidNumber, offset))?;
                    OmniValue::Integer(number)
                }
            }
            Self::String(value) => OmniValue::String(value.text().into_owned()),
            Self::Array(items) => OmniValue::Array(
                items
                    .into_iter()
                    .map(Self::into_omni)
                    .collect::<Result<_, _>>()?,
            ),
            Self::Object(entries) => OmniValue::Map(
                entries
                    .into_iter()
                    .map(|(key, value)| Ok((key.into_owned(), value.into_omni()?)))
                    .collect::<Result<_, JsonError>>()?,
            ),
        })
    }
}

impl From<RawValue<'_>> for Value {
    fn from(value: RawValue<'_>) -> Self {
        match value {
            RawValue::Null => Self::Null,
            RawValue::Bool(value) => Self::Bool(value),
            RawValue::Number { lexeme, .. } => Self::Number(lexeme.into()),
            RawValue::String(value) => Self::String(value.text().into_owned()),
            RawValue::Array(items) => Self::Array(items.into_iter().map(Self::from).collect()),
            RawValue::Object(entries) => Self::Object(
                entries
                    .into_iter()
                    .map(|(key, value)| (key.into_owned(), Self::from(value)))
                    .collect(),
            ),
        }
    }
}
