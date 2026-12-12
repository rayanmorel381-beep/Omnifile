pub fn parse(input: &[u8]) -> Result<super::value::MaoProject, super::error::MaoError> {
    crate::mao::project::parser::parse(input, super::value::ProjectFormat::FlStudio)
}
