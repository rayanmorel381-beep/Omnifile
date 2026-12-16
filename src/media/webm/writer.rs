use super::parser;
use crate::{
    api::{ConvertError, OmniValue},
    media::mkv,
};

pub(crate) fn write_omni(value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    parser::check_tracks(value)?;
    mkv::writer::write_as(value, "webm")
}
