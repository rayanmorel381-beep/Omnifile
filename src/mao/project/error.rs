#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaoError {
    Empty,
    Invalid(&'static str),
    Io(String),
}
impl std::fmt::Display for MaoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => f.write_str("empty MAO document"),
            Self::Invalid(s) => f.write_str(s),
            Self::Io(s) => f.write_str(s),
        }
    }
}
impl std::error::Error for MaoError {}
