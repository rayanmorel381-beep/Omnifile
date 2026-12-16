use super::value::{MaoProject, ProjectFormat};
use crate::core::omni::errors::MaoError;
pub fn parse(input: &[u8], format: ProjectFormat) -> Result<MaoProject, MaoError> {
    if input.is_empty() {
        return Err(MaoError::Empty);
    }
    Ok(MaoProject {
        format,
        name: String::new(),
        ..Default::default()
    })
}
