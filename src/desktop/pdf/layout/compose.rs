use super::{assets::PdfImageAsset, blocks::Composer, flow::LEFT};
use crate::api::ConvertError;
use crate::desktop::txt::parser::Block;

pub(crate) struct Composition<'a, 'b> {
    pub(in crate::desktop::pdf) pages: Vec<Vec<super::page::Paint>>,
    pub(in crate::desktop::pdf) images: Vec<&'a PdfImageAsset<'b>>,
}

pub(crate) fn compose<'a, 'b>(
    tree: &Block,
    assets: &'a [PdfImageAsset<'b>],
) -> Result<Composition<'a, 'b>, ConvertError> {
    if assets.len() > MAX_IMAGES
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
    Ok(Composition {
        pages: composer.flow.pages,
        images: composer.used,
    })
}

pub(crate) const MAX_IMAGES: usize = 32;
