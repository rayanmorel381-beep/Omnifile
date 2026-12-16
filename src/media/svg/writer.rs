use super::parser;
use crate::api::{ConvertError, OmniValue};

pub(crate) fn write_omni(value: &OmniValue) -> Result<String, ConvertError> {
    let text = value
        .as_str()
        .ok_or_else(|| ConvertError::structure("svg: expected an SVG XML string"))?;
    parser::validate(text.as_bytes())?;
    Ok(text.into())
}
