use std::collections::BTreeSet;

use super::{OmniDeserialize, OmniSerialize};
use crate::api::{ConvertError, OmniValue};

pub fn required_field<'a>(value: &'a OmniValue, name: &str) -> Result<&'a OmniValue, ConvertError> {
    let fields = value.as_map().ok_or_else(|| type_error("object", value))?;
    let mut matches = fields.iter().filter(|(key, _)| key == name);
    let first = matches
        .next()
        .map(|(_, value)| value)
        .ok_or_else(|| ConvertError::structure(format!("missing required field `{name}`")))?;
    if matches.next().is_some() {
        return Err(ConvertError::structure(format!("duplicate field `{name}`")));
    }
    Ok(first)
}

pub fn optional_field<'a>(
    value: &'a OmniValue,
    name: &str,
) -> Result<Option<&'a OmniValue>, ConvertError> {
    let fields = value.as_map().ok_or_else(|| type_error("object", value))?;
    let mut matches = fields.iter().filter(|(key, _)| key == name);
    let first = matches.next().map(|(_, value)| value);
    if matches.next().is_some() {
        return Err(ConvertError::structure(format!("duplicate field `{name}`")));
    }
    Ok(first)
}

pub fn default_field<T: OmniDeserialize + Default>(
    value: &OmniValue,
    name: &str,
) -> Result<T, ConvertError> {
    optional_field(value, name)?
        .map(|item| T::from_omni_value(item).map_err(|e| at(e, name)))
        .transpose()
        .map(|value| value.unwrap_or_default())
}

#[derive(Default)]
pub struct OmniMapBuilder {
    fields: Vec<(String, OmniValue)>,
}

impl OmniMapBuilder {
    pub fn field<T: OmniSerialize + ?Sized>(
        &mut self,
        name: &str,
        value: &T,
    ) -> Result<&mut Self, ConvertError> {
        if self.fields.iter().any(|(key, _)| key == name) {
            return Err(ConvertError::structure(format!("duplicate field `{name}`")));
        }
        self.fields.push((
            name.to_owned(),
            value.to_omni_value().map_err(|e| at(e, name))?,
        ));
        Ok(self)
    }

    pub fn field_value(&mut self, name: &str, value: OmniValue) -> Result<&mut Self, ConvertError> {
        if self.fields.iter().any(|(key, _)| key == name) {
            return Err(ConvertError::structure(format!("duplicate field `{name}`")));
        }
        self.fields.push((name.to_owned(), value));
        Ok(self)
    }

    pub fn finish(self) -> OmniValue {
        OmniValue::Map(self.fields)
    }
}

pub(super) fn type_error(expected: &str, found: &OmniValue) -> ConvertError {
    ConvertError::structure(format!("expected {expected}, found {}", found.type_name()))
}
pub(super) fn at(mut error: ConvertError, segment: &str) -> ConvertError {
    use crate::core::omni::errors::ConvertErrorKind;
    match &mut error.kind {
        ConvertErrorKind::ParseError(message) | ConvertErrorKind::InvalidStructure(message) => {
            *message = format!("at `{segment}`: {message}");
        }
        ConvertErrorKind::UnsupportedConversion | ConvertErrorKind::UnsupportedFormat(_) => {}
    }
    error
}

pub fn field<T: OmniDeserialize>(value: &OmniValue, name: &str) -> Result<T, ConvertError> {
    T::from_omni_value(required_field(value, name)?).map_err(|e| at(e, name))
}

pub fn deny_unknown_fields(value: &OmniValue, allowed: &[&str]) -> Result<(), ConvertError> {
    let fields = value.as_map().ok_or_else(|| type_error("object", value))?;
    let mut seen = BTreeSet::new();
    for (key, _) in fields {
        if !seen.insert(key) {
            return Err(ConvertError::structure(format!("duplicate field `{key}`")));
        }
        if !allowed.contains(&key.as_str()) {
            return Err(ConvertError::structure(format!("unknown field `{key}`")));
        }
    }
    Ok(())
}
