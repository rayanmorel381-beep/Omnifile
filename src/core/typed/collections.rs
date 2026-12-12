use std::collections::BTreeMap;

use super::fields::{at, type_error};
use super::{OmniDeserialize, OmniSerialize};
use crate::api::{ConvertError, OmniValue};

impl<T: OmniSerialize> OmniSerialize for Option<T> {
    fn to_omni_value(&self) -> Result<OmniValue, ConvertError> {
        match self {
            Some(value) => value.to_omni_value(),
            None => Ok(OmniValue::Null),
        }
    }
}

impl<T: OmniDeserialize> OmniDeserialize for Option<T> {
    fn from_omni_value(value: &OmniValue) -> Result<Self, ConvertError> {
        if value.is_null() {
            Ok(None)
        } else {
            T::from_omni_value(value).map(Some)
        }
    }
}

impl<T: OmniSerialize> OmniSerialize for Vec<T> {
    fn to_omni_value(&self) -> Result<OmniValue, ConvertError> {
        self.iter()
            .enumerate()
            .map(|(index, item)| {
                item.to_omni_value()
                    .map_err(|e| at(e, &format!("[{index}]")))
            })
            .collect::<Result<Vec<_>, _>>()
            .map(OmniValue::Array)
    }
}

impl<T: OmniDeserialize> OmniDeserialize for Vec<T> {
    fn from_omni_value(value: &OmniValue) -> Result<Self, ConvertError> {
        value
            .as_array()
            .ok_or_else(|| type_error("array", value))?
            .iter()
            .enumerate()
            .map(|(index, item)| T::from_omni_value(item).map_err(|e| at(e, &format!("[{index}]"))))
            .collect()
    }
}

impl<T: OmniSerialize> OmniSerialize for BTreeMap<String, T> {
    fn to_omni_value(&self) -> Result<OmniValue, ConvertError> {
        self.iter()
            .map(|(k, v)| Ok((k.clone(), v.to_omni_value().map_err(|e| at(e, k))?)))
            .collect::<Result<Vec<_>, _>>()
            .map(OmniValue::Map)
    }
}

impl<T: OmniDeserialize> OmniDeserialize for BTreeMap<String, T> {
    fn from_omni_value(value: &OmniValue) -> Result<Self, ConvertError> {
        let fields = value.as_map().ok_or_else(|| type_error("object", value))?;
        let mut output = Self::new();
        for (key, value) in fields {
            if output.contains_key(key) {
                return Err(ConvertError::structure(format!(
                    "duplicate map key `{key}`"
                )));
            }
            output.insert(
                key.clone(),
                T::from_omni_value(value).map_err(|e| at(e, key))?,
            );
        }
        Ok(output)
    }
}
