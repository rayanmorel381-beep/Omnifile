use super::content::Text;
use crate::core::omni::errors::PdfError;
use crate::desktop::pdf::{
    layout::page::Page,
    parser::{Document, PdfParser, pages},
    value::PdfValue,
};

pub(crate) fn extract(input: &[u8]) -> Result<(PdfValue, String), PdfError> {
    let mut parser = PdfParser::new(input);
    let doc = parser.document()?;
    let (page_count, text) = read_pages(&doc, false, || parser.invalid_object())?;
    Ok((
        PdfValue::Document {
            version: doc.version,
            page_count,
        },
        text.finish(),
    ))
}

pub(crate) fn read_layout(input: &[u8]) -> Result<Vec<Page>, PdfError> {
    let mut parser = PdfParser::new(input);
    let doc = parser.document()?;
    let (_, text) = read_pages(&doc, true, || parser.invalid_object())?;
    Ok(text.finish_layout())
}

fn read_pages<'a, 'b>(
    doc: &'b Document<'a>,
    layout: bool,
    error: impl FnOnce() -> PdfError,
) -> Result<(usize, Text<'a, 'b>), PdfError> {
    let mut text = Text::new(&doc.objects, layout);
    let count = pages::visit(&doc.objects, layout, |page, resources, bounds| {
        text.page(page, resources, bounds)
    })
    .ok_or_else(error)?;
    Ok((count, text))
}
