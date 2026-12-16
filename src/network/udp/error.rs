#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UdpError {
    Truncated,
    InvalidLength,
    InvalidChecksum,
}

impl std::fmt::Display for UdpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "UDP error: {self:?}")
    }
}

impl std::error::Error for UdpError {}
