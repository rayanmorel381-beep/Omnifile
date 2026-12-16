use super::parser;
use crate::{
    api::{ConvertError, OmniValue},
    media::mp4,
};

pub(crate) fn write_omni(value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    mp4::codec::write_as(value, "m4a", parser::profile)
}
