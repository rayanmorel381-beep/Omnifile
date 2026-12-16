pub fn read(input: &[u8]) -> Result<super::value::MaoProject, crate::core::omni::errors::MaoError> {
    super::parser::parse(input)
}
