//! PDF serialization.

mod content;
mod serialize;
mod symbols;
mod text;

pub use text::write_pdf;
pub(crate) use text::write_pdf_checked;

pub(crate) fn write_pdf_omni(
    value: &crate::core::omni::value::OmniValue,
) -> Result<String, crate::core::omni::errors::ConvertError> {
    let text = crate::core::omni::renderer::compact_string(value);
    write_pdf_checked(&text).map_err(|character| {
        crate::core::omni::errors::ConvertError::structure(format!(
            "PDF output cannot encode character {character:?}"
        ))
    })
}

pub use super::layout::assets::PdfImageAsset;
pub(crate) use serialize::render;
