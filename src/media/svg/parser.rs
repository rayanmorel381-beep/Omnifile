use crate::{
    api::{ConvertError, OmniValue},
    core::omni::value::field,
};

pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError> {
    let root = crate::desktop::xml::parser::parse_package_xml(input)
        .map_err(|error| ConvertError::parse(format!("svg: {error}")))?;
    let tag = field(&root, "@tag").and_then(OmniValue::as_str);
    let attrs = field(&root, "@attrs");
    let svg = match tag {
        Some("svg") => attrs
            .and_then(|attrs| field(attrs, "xmlns"))
            .is_none_or(|ns| ns.as_str() == Some("http://www.w3.org/2000/svg")),
        Some(qualified) => qualified.split_once(':').is_some_and(|(prefix, local)| {
            local == "svg"
                && attrs
                    .and_then(|attrs| field(attrs, &format!("xmlns:{prefix}")))
                    .and_then(OmniValue::as_str)
                    == Some("http://www.w3.org/2000/svg")
        }),
        None => false,
    };
    if !svg {
        return Err(ConvertError::parse(
            "svg: expected a single SVG document root",
        ));
    }
    Ok(())
}

pub(crate) fn parse_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    validate(input)?;
    let text =
        std::str::from_utf8(input).map_err(|_| ConvertError::parse("svg: expected UTF-8"))?;
    Ok(OmniValue::String(text.into()))
}
