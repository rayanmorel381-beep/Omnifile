#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ipv4Error {
    Truncated,
    InvalidVersion,
    InvalidHeaderLength,
    InvalidTotalLength,
    InvalidChecksum,
}
impl std::fmt::Display for Ipv4Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "IPv4 error: {self:?}")
    }
}
impl std::error::Error for Ipv4Error {}
