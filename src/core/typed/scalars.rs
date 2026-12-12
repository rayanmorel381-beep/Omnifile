use super::fields::type_error;
use super::{OmniDeserialize, OmniSerialize};
use crate::api::{ConvertError, OmniValue};

impl OmniSerialize for OmniValue {
    fn to_omni_value(&self) -> Result<OmniValue, ConvertError> {
        Ok(self.clone())
    }
}

impl OmniDeserialize for OmniValue {
    fn from_omni_value(value: &OmniValue) -> Result<Self, ConvertError> {
        Ok(value.clone())
    }
}

impl OmniSerialize for bool {
    fn to_omni_value(&self) -> Result<OmniValue, ConvertError> {
        Ok(OmniValue::Bool(*self))
    }
}

impl OmniDeserialize for bool {
    fn from_omni_value(value: &OmniValue) -> Result<Self, ConvertError> {
        match value {
            OmniValue::Bool(value) => Ok(*value),
            _ => Err(type_error("boolean", value)),
        }
    }
}

impl OmniSerialize for str {
    fn to_omni_value(&self) -> Result<OmniValue, ConvertError> {
        Ok(OmniValue::String(self.to_owned()))
    }
}

impl OmniSerialize for String {
    fn to_omni_value(&self) -> Result<OmniValue, ConvertError> {
        self.as_str().to_omni_value()
    }
}

impl OmniDeserialize for String {
    fn from_omni_value(value: &OmniValue) -> Result<Self, ConvertError> {
        value
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| type_error("string", value))
    }
}

macro_rules! impl_integer {
    ($($ty:ty),+ $(,)?) => {$ (
        impl OmniSerialize for $ty {
            fn to_omni_value(&self) -> Result<OmniValue, ConvertError> {
                i64::try_from(*self).map(OmniValue::Integer)
                    .map_err(|_| ConvertError::structure("integer exceeds Omnifile's signed 64-bit range"))
            }
        }
        impl OmniDeserialize for $ty {
            fn from_omni_value(value: &OmniValue) -> Result<Self, ConvertError> {
                let number = value.as_integer().ok_or_else(|| type_error("integer", value))?;
                <$ty>::try_from(number)
                    .map_err(|_| ConvertError::structure(concat!("integer is outside ", stringify!($ty), " range")))
            }
        }
    )+};
}
impl_integer!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

impl OmniSerialize for f64 {
    fn to_omni_value(&self) -> Result<OmniValue, ConvertError> {
        if !self.is_finite() {
            return Err(ConvertError::structure("non-finite float"));
        }
        Ok(OmniValue::Float(*self))
    }
}

impl OmniDeserialize for f64 {
    fn from_omni_value(value: &OmniValue) -> Result<Self, ConvertError> {
        match value {
            OmniValue::Float(number) => Ok(*number),
            OmniValue::Integer(number) => Ok(*number as f64),
            _ => Err(type_error("number", value)),
        }
    }
}

impl OmniSerialize for f32 {
    fn to_omni_value(&self) -> Result<OmniValue, ConvertError> {
        f64::from(*self).to_omni_value()
    }
}

impl OmniDeserialize for f32 {
    fn from_omni_value(value: &OmniValue) -> Result<Self, ConvertError> {
        let number = f64::from_omni_value(value)?;
        let narrowed = number as f32;
        if number.is_finite() && !narrowed.is_finite() {
            return Err(ConvertError::structure("number is outside f32 range"));
        }
        Ok(narrowed)
    }
}
