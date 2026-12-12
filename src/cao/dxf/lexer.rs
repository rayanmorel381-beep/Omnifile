use super::error::DxfError;
pub(crate) fn pairs(input: &str) -> Result<Vec<(&str, &str)>, DxfError> {
    let lines: Vec<&str> = input.lines().map(str::trim_end).collect();
    if lines.len() % 2 != 0 {
        return Err(DxfError::UnexpectedEof);
    }
    Ok(lines
        .chunks_exact(2)
        .map(|p| (p[0].trim(), p[1].trim()))
        .collect())
}
