#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DxfError {
    Invalid(&'static str),
    UnexpectedEof,
    Number,
}
