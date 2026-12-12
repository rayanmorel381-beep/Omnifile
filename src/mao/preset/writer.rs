pub fn write(value: &super::value::MaoProject) -> Result<Vec<u8>, super::error::MaoError> {
    crate::mao::project::writer::write(value)
}
