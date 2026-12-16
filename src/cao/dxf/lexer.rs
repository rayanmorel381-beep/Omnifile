use crate::core::omni::errors::{ExchangeError, ExchangeResult};
pub(crate) fn pairs(input: &str) -> ExchangeResult<Vec<(&str, &str)>> {
    let lines: Vec<&str> = input.lines().map(str::trim_end).collect();
    if !lines.len().is_multiple_of(2) {
        return Err(ExchangeError::UnexpectedEof);
    }
    Ok(lines
        .chunks_exact(2)
        .map(|p| (p[0].trim(), p[1].trim()))
        .collect())
}
