use crate::{
    api::{ConvertError, OmniValue},
    core::omni::value::field,
    media::mp4,
};

pub(crate) fn parse_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    mp4::codec::parse_as(input, "m4a", profile)
}

pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError> {
    parse_omni(input).map(|_| ())
}

pub(super) fn profile(brand: &[u8], tracks: &[OmniValue]) -> Result<(), ConvertError> {
    if !matches!(
        brand.get(..4),
        Some(b"M4A " | b"M4B " | b"isom" | b"iso2" | b"mp41" | b"mp42")
    ) || !tracks
        .iter()
        .all(|track| field(track, "handler").and_then(OmniValue::as_str) == Some("soun"))
    {
        return Err(ConvertError::structure(
            "m4a: expected an audio-only ISO BMFF container",
        ));
    }
    Ok(())
}
