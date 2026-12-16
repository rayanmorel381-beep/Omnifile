#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archive {
    pub json: Vec<u8>,
}
pub fn parse(input: &[u8]) -> Result<Archive, String> {
    let text = std::str::from_utf8(input).map_err(|_| "HAR must be UTF-8")?;
    if !text.contains("\"log\"") || !text.contains("\"version\"") {
        return Err("HAR requires log.version and log fields".into());
    }
    Ok(Archive {
        json: input.to_vec(),
    })
}
pub fn write(a: &Archive) -> Vec<u8> {
    a.json.clone()
}
