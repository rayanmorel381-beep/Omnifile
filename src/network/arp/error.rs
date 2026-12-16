#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArpError {
    Truncated,
    InvalidHardware,
    InvalidProtocol,
    InvalidLength,
}
impl std::fmt::Display for ArpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ARP error: {self:?}")
    }
}
impl std::error::Error for ArpError {}
