use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(String),
    String(String),
    Array(Vec<Self>),
    Object(BTreeMap<String, Self>),
}

impl Value {
    pub fn as_str(&self) -> Option<&str> {
        if let Self::String(s) = self {
            Some(s)
        } else {
            None
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        self.number()?.parse().ok()
    }

    pub fn as_u64(&self) -> Option<u64> {
        self.number()?.parse().ok()
    }

    pub fn as_i64(&self) -> Option<i64> {
        self.number()?.parse().ok()
    }

    pub fn as_array(&self) -> Option<&Vec<Self>> {
        if let Self::Array(a) = self {
            Some(a)
        } else {
            None
        }
    }

    pub fn as_array_mut(&mut self) -> Option<&mut Vec<Self>> {
        if let Self::Array(a) = self {
            Some(a)
        } else {
            None
        }
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, Self>> {
        if let Self::Object(o) = self {
            Some(o)
        } else {
            None
        }
    }

    pub fn is_string(&self) -> bool {
        self.as_str().is_some()
    }
    pub fn is_array(&self) -> bool {
        self.as_array().is_some()
    }
    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    pub fn get(&self, key: &str) -> Option<&Self> {
        self.as_object()?.get(key)
    }

    pub fn pointer(&self, path: &str) -> Option<&Self> {
        if path.is_empty() {
            return Some(self);
        }
        path.strip_prefix('/')?
            .split('/')
            .try_fold(self, |value, token| {
                let mut chars = token.chars();
                let mut key = String::new();
                while let Some(ch) = chars.next() {
                    key.push(if ch == '~' {
                        match chars.next()? {
                            '0' => '~',
                            '1' => '/',
                            _ => return None,
                        }
                    } else {
                        ch
                    });
                }
                if let Some(array) = value.as_array() {
                    if key.is_empty()
                        || (key.len() > 1 && key.starts_with('0'))
                        || !key.bytes().all(|b| b.is_ascii_digit())
                    {
                        return None;
                    }
                    array.get(key.parse::<usize>().ok()?)
                } else {
                    value.get(&key)
                }
            })
    }

    pub(crate) fn number(&self) -> Option<&str> {
        if let Self::Number(n) = self {
            Some(n)
        } else {
            None
        }
    }
}

use std::ops::{Index, IndexMut};

impl Index<&str> for Value {
    type Output = Self;
    fn index(&self, key: &str) -> &Self {
        self.get(key).unwrap_or(&Self::Null)
    }
}

impl IndexMut<&str> for Value {
    fn index_mut(&mut self, key: &str) -> &mut Self {
        if matches!(self, Self::Null) {
            *self = Self::Object(BTreeMap::new());
        }
        match self {
            Self::Object(map) => map.entry(key.to_owned()).or_insert(Self::Null),
            _ => panic!("cannot index a non-object JSON value by key"),
        }
    }
}

impl Index<&String> for Value {
    type Output = Self;
    fn index(&self, key: &String) -> &Self {
        &self[key.as_str()]
    }
}

impl IndexMut<&String> for Value {
    fn index_mut(&mut self, key: &String) -> &mut Self {
        &mut self[key.as_str()]
    }
}

impl Index<usize> for Value {
    type Output = Self;
    fn index(&self, index: usize) -> &Self {
        self.as_array()
            .and_then(|a| a.get(index))
            .unwrap_or(&Self::Null)
    }
}

impl PartialEq<&str> for Value {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == Some(*other)
    }
}

impl PartialEq<String> for Value {
    fn eq(&self, other: &String) -> bool {
        self.as_str() == Some(other.as_str())
    }
}

impl PartialEq<Value> for String {
    fn eq(&self, other: &Value) -> bool {
        other == self
    }
}

impl PartialEq<bool> for Value {
    fn eq(&self, other: &bool) -> bool {
        matches!(self, Self::Bool(b) if b == other)
    }
}

impl PartialEq<f64> for Value {
    fn eq(&self, other: &f64) -> bool {
        self.as_f64() == Some(*other)
    }
}

#[cfg(feature = "yaml")]
use crate::core::omni::value::OmniValue;
#[cfg(feature = "yaml")]
pub(crate) fn from_yaml_value(
    value: OmniValue,
) -> Result<crate::desktop::json::document::Value, String> {
    use crate::desktop::json::document::Value;
    use std::collections::BTreeMap;
    Ok(match value {
        OmniValue::Null => Value::Null,
        OmniValue::Bool(b) => Value::Bool(b),
        OmniValue::Integer(n) => Value::Number(n.to_string()),
        OmniValue::Float(n) if n.is_finite() => Value::Number(n.to_string()),
        OmniValue::Float(_) => {
            return Err("non-finite YAML numbers cannot be represented as JSON".into());
        }
        OmniValue::String(s) => Value::String(s),
        OmniValue::Array(a) => Value::Array(
            a.into_iter()
                .map(from_yaml_value)
                .collect::<Result<_, _>>()?,
        ),
        OmniValue::Map(fields) => {
            let mut object = BTreeMap::new();
            for (key, entry) in fields {
                if object.insert(key, from_yaml_value(entry)?).is_some() {
                    return Err("duplicate YAML key".into());
                }
            }
            Value::Object(object)
        }
        OmniValue::Table { .. } => return Err("unexpected YAML table".into()),
    })
}
