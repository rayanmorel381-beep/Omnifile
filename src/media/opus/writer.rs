use super::parser;
use crate::{
    api::{ConvertError, OmniValue},
    media::ogg,
};

pub(crate) fn write_omni(value: &OmniValue) -> Result<Vec<u8>, ConvertError> {
    let output = ogg::write_omni(value)?;
    parser::validate(&output)?;
    Ok(output)
}
