pub fn read(input: &[u8]) -> Result<super::value::MaoProject, super::error::MaoError> {
    super::parser::parse(input)
}
