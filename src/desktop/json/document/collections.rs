use super::{Decode, Encode, Error, Value, read::invalid};
use std::collections::BTreeMap;

impl<T: Encode> Encode for [T] {
    fn encode(&self) -> Value {
        Value::Array(self.iter().map(Encode::encode).collect())
    }
}
impl<T: Encode> Encode for Vec<T> {
    fn encode(&self) -> Value {
        self.as_slice().encode()
    }
}
impl<T: Encode, const N: usize> Encode for [T; N] {
    fn encode(&self) -> Value {
        self.as_slice().encode()
    }
}
impl<T: Decode> Decode for Vec<T> {
    fn decode(value: Value) -> Result<Self, Error> {
        match value {
            Value::Array(a) => a.into_iter().map(T::decode).collect(),
            _ => Err(invalid("expected array")),
        }
    }
}
impl<T: Decode, const N: usize> Decode for [T; N] {
    fn decode(value: Value) -> Result<Self, Error> {
        Vec::<T>::decode(value)?
            .try_into()
            .map_err(|_| invalid("incorrect array length"))
    }
}
impl<T: Encode> Encode for Option<T> {
    fn encode(&self) -> Value {
        self.as_ref().map_or(Value::Null, Encode::encode)
    }
}
impl<T: Decode> Decode for Option<T> {
    fn decode(value: Value) -> Result<Self, Error> {
        if value.is_null() {
            Ok(None)
        } else {
            T::decode(value).map(Some)
        }
    }
}
impl<T: Encode> Encode for BTreeMap<String, T> {
    fn encode(&self) -> Value {
        Value::Object(
            self.iter()
                .map(|(key, value)| (key.clone(), value.encode()))
                .collect(),
        )
    }
}
impl<T: Decode> Decode for BTreeMap<String, T> {
    fn decode(value: Value) -> Result<Self, Error> {
        match value {
            Value::Object(fields) => fields
                .into_iter()
                .map(|(key, value)| Ok((key, T::decode(value)?)))
                .collect(),
            _ => Err(invalid("expected object")),
        }
    }
}
