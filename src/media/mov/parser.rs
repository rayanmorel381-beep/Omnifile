use crate::{
    api::{ConvertError, OmniValue},
    media::mp4,
};

pub(crate) fn parse_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    mp4::codec::parse_as(input, "mov", profile)
}

pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError> {
    parse_omni(input).map(|_| ())
}

pub(super) fn profile(brand: &[u8], _: &[OmniValue]) -> Result<(), ConvertError> {
    if brand.get(..4) != Some(b"qt  ") {
        return Err(ConvertError::structure(
            "mov: expected QuickTime file type (qt)",
        ));
    }
    Ok(())
}
