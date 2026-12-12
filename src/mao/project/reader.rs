use super::{
    error::MaoError,
    parser,
    value::{MaoProject, ProjectFormat},
};
use std::io::Read;
pub fn read<R: Read>(reader: &mut R, format: ProjectFormat) -> Result<MaoProject, MaoError> {
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .map_err(|e| MaoError::Io(e.to_string()))?;
    parser::parse(&bytes, format)
}
