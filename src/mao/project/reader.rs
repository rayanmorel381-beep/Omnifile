use super::{
    parser,
    value::{MaoProject, ProjectFormat},
};
use crate::core::omni::errors::MaoError;
use std::io::Read;
pub fn read<R: Read>(reader: &mut R, format: ProjectFormat) -> Result<MaoProject, MaoError> {
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .map_err(|e| MaoError::Io(e.to_string()))?;
    parser::parse(&bytes, format)
}
