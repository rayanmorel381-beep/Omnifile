use crate::api::ConvertError;

pub(super) fn invalid(message: &str) -> ConvertError {
    ConvertError::structure(format!("MP4: {message}"))
}
