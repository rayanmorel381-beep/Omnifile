#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZipError {
    Invalid(&'static str),
    UnexpectedEof,
    Unsupported(&'static str),
    Utf8,
}

impl std::fmt::Display for ZipError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(reason) | Self::Unsupported(reason) => write!(f, "ZIP: {reason}"),
            Self::UnexpectedEof => f.write_str("ZIP: truncated archive"),
            Self::Utf8 => f.write_str("ZIP: member name is not UTF-8"),
        }
    }
}

impl std::error::Error for ZipError {}

impl From<ZipError> for crate::core::omni::errors::ConvertError {
    fn from(error: ZipError) -> Self {
        Self::parse(error.to_string())
    }
}
