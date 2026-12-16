#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TcpError {
    Truncated,
    InvalidHeaderLength,
    InvalidChecksum,
}

impl std::fmt::Display for TcpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TCP error: {self:?}")
    }
}
impl std::error::Error for TcpError {}
