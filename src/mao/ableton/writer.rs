pub fn write(
    value: &super::value::MaoProject,
) -> Result<Vec<u8>, crate::core::omni::errors::MaoError> {
    crate::mao::project::writer::write(value)
}
