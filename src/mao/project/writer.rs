use super::value::MaoProject;
use crate::core::omni::errors::MaoError;
pub fn write(project: &MaoProject) -> Result<Vec<u8>, MaoError> {
    if project.name.len() > 1_000_000 {
        return Err(MaoError::Invalid("MAO project name is too large"));
    }
    Ok(project.name.as_bytes().to_vec())
}
