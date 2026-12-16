#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IcmpError {
    Truncated,
    InvalidChecksum,
}
impl std::fmt::Display for IcmpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ICMP error: {self:?}")
    }
}
impl std::error::Error for IcmpError {}
