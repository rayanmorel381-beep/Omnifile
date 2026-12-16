pub fn parse(
    input: &[u8],
) -> Result<super::value::MaoProject, crate::core::omni::errors::MaoError> {
    crate::mao::project::parser::parse(input, super::value::ProjectFormat::MusicXml)
}
