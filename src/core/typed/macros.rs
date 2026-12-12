#[macro_export]
macro_rules! omni_struct {
    ($ty:ident { $($name:ident : $field_ty:ty),* $(,)? }) => {
        impl $crate::api::typed::OmniSerialize for $ty {
            fn to_omni_value(&self) -> ::core::result::Result<$crate::api::OmniValue, $crate::api::ConvertError> {
                let mut map = $crate::api::typed::OmniMapBuilder::default();
                $(map.field(stringify!($name), &self.$name)?;)*
                ::core::result::Result::Ok(map.finish())
            }
        }
        impl $crate::api::typed::OmniDeserialize for $ty {
            fn from_omni_value(value: &$crate::api::OmniValue) -> ::core::result::Result<Self, $crate::api::ConvertError> {
                $crate::api::typed::deny_unknown_fields(value, &[$(stringify!($name)),*])?;
                ::core::result::Result::Ok(Self { $($name: $crate::api::typed::field::<$field_ty>(value, stringify!($name))?),* })
            }
        }
    };
}

#[macro_export]
macro_rules! omni_unit_enum {
    ($ty:ident { $($variant:ident),+ $(,)? }) => {
        impl $crate::api::typed::OmniSerialize for $ty {
            fn to_omni_value(&self) -> ::core::result::Result<$crate::api::OmniValue, $crate::api::ConvertError> {
                ::core::result::Result::Ok($crate::api::OmniValue::String(match self { $(Self::$variant => stringify!($variant)),+ }.to_owned()))
            }
        }
        impl $crate::api::typed::OmniDeserialize for $ty {
            fn from_omni_value(value: &$crate::api::OmniValue) -> ::core::result::Result<Self, $crate::api::ConvertError> {
                match value.as_str() {
                    $(::core::option::Option::Some(stringify!($variant)) => ::core::result::Result::Ok(Self::$variant),)+
                    _ => ::core::result::Result::Err($crate::api::ConvertError::structure(concat!("invalid ", stringify!($ty), " variant"))),
                }
            }
        }
    };
}
