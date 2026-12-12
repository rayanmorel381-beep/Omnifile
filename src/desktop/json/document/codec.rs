use super::{Error, Value, read::invalid};

pub trait Encode {
    fn encode(&self) -> Value;
}

pub trait Decode: Sized {
    fn decode(value: Value) -> Result<Self, Error>;
}

impl Encode for Value {
    fn encode(&self) -> Value {
        self.clone()
    }
}
impl Decode for Value {
    fn decode(value: Value) -> Result<Self, Error> {
        Ok(value)
    }
}

impl<T: Encode + ?Sized> Encode for &T {
    fn encode(&self) -> Value {
        T::encode(self)
    }
}

impl Encode for str {
    fn encode(&self) -> Value {
        Value::String(self.into())
    }
}
impl Encode for String {
    fn encode(&self) -> Value {
        self.as_str().encode()
    }
}
impl Decode for String {
    fn decode(value: Value) -> Result<Self, Error> {
        match value {
            Value::String(s) => Ok(s),
            _ => Err(invalid("expected string")),
        }
    }
}

impl Encode for bool {
    fn encode(&self) -> Value {
        Value::Bool(*self)
    }
}
impl Decode for bool {
    fn decode(value: Value) -> Result<Self, Error> {
        match value {
            Value::Bool(b) => Ok(b),
            _ => Err(invalid("expected boolean")),
        }
    }
}

macro_rules! numbers {
    ($($t:ty),+ $(,)?) => {$(
        impl Encode for $t {
            fn encode(&self) -> Value { Value::Number(self.to_string()) }
        }
        impl Decode for $t {
            fn decode(value: Value) -> Result<Self, Error> {
                value.number().and_then(|n| n.parse().ok()).ok_or_else(|| invalid("invalid numeric value"))
            }
        }
    )+};
}
numbers!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

impl Encode for f64 {
    fn encode(&self) -> Value {
        if self.is_finite() {
            Value::Number(self.to_string())
        } else {
            Value::Null
        }
    }
}
impl Decode for f64 {
    fn decode(value: Value) -> Result<Self, Error> {
        value
            .as_f64()
            .filter(|n| n.is_finite())
            .ok_or_else(|| invalid("expected finite number"))
    }
}
