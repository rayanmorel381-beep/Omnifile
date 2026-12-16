use crate::{
    api::{ConvertError, OmniValue},
    core::omni::value::field,
    media::mkv,
};

pub(crate) fn parse_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    let value = mkv::parser::parse_as(input, "webm")?;
    check_tracks(&value)?;
    Ok(value)
}

pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError> {
    parse_omni(input).map(|_| ())
}

pub(super) fn check_tracks(value: &OmniValue) -> Result<(), ConvertError> {
    let error = || ConvertError::structure("webm: expected VP8, VP9, AV1, Opus or Vorbis tracks");
    let tracks = field(value, "tracks")
        .and_then(OmniValue::as_array)
        .ok_or_else(error)?;
    for track in tracks {
        let codec = field(track, "codec_id").and_then(OmniValue::as_str);
        let kind = field(track, "type").and_then(OmniValue::as_integer);
        if !matches!(
            (codec, kind),
            (Some("V_VP8" | "V_VP9" | "V_AV1"), Some(1)) | (Some("A_OPUS" | "A_VORBIS"), Some(2))
        ) {
            return Err(error());
        }
    }
    Ok(())
}
