#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    UnexpectedEof,
    Unsupported,
}
