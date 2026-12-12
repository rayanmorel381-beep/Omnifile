use super::PdfImageAsset;
use super::{blocks::Composer, document, flow::LEFT};
use crate::api::ConvertError;
use crate::text::rich_text::Block;

pub(crate) fn render(tree: &Block, assets: &[PdfImageAsset<'_>]) -> Result<Vec<u8>, ConvertError> {
    if assets.len() > 32
        || assets
            .iter()
            .try_fold(0usize, |sum, image| sum.checked_add(image.jpeg.len()))
            .is_none_or(|sum| sum > 16 * 1024 * 1024)
    {
        return Err(ConvertError::structure("PDF image limit exceeded"));
    }
    let mut composer = Composer::new(assets);
    composer.block(tree, LEFT).map_err(|c| {
        ConvertError::structure(format!(
            "PDF export cannot represent {c:?} with the current fonts"
        ))
    })?;
    Ok(document::finish(composer.flow, &composer.used).into_bytes())
}

pub(crate) fn validate_image_references(refs: &[String]) -> Result<(), ConvertError> {
    if refs.len() > 32 {
        return Err(ConvertError::structure(
            "Markdown exceeds the 32-image export limit",
        ));
    }
    Ok(())
}
