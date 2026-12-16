#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ipv6Error {
    Truncated,
    InvalidVersion,
    InvalidPayloadLength,
}
impl std::fmt::Display for Ipv6Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "IPv6 error: {self:?}")
    }
}
impl std::error::Error for Ipv6Error {}
