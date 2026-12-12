use super::content::Text;
use crate::desktop::pdf::{
    error::PdfError,
    parser::{PdfParser, pages},
    value::PdfValue,
};

impl PdfParser<'_> {
    pub(crate) fn extract(self) -> Result<(PdfValue, String), PdfError> {
        self.extract_pages(|_| (), |_, _| Some(()))
    }

    pub(super) fn extract_with_ocr(
        self,
        mut recognize: impl FnMut(usize) -> Result<String, crate::api::ConvertError>,
    ) -> Result<(PdfValue, String), crate::api::ConvertError> {
        let input = self.source();
        let mut number = 0;
        let mut failure = None;
        let document = self.extract_pages(
            |text| text.as_str().len(),
            |text, start| {
                number += 1;
                if !text.as_str()[start..].trim().is_empty() {
                    return Some(());
                }
                match recognize(number) {
                    Ok(page) => text.append(page.trim(), '\n'),
                    Err(error) => {
                        failure = Some(error);
                        None
                    }
                }
            },
        );
        if let Some(error) = failure {
            return Err(error);
        }
        document.map_err(|error| {
            let pos = error.line_column(input);
            crate::api::ConvertError::parse(format!(
                "{:?} at {}:{}",
                error.kind, pos.line, pos.column
            ))
        })
    }

    fn extract_pages<M>(
        mut self,
        before_page: impl Fn(&Text<'_, '_>) -> M,
        mut after_page: impl FnMut(&mut Text<'_, '_>, M) -> Option<()>,
    ) -> Result<(PdfValue, String), PdfError> {
        let (version, objects) = self.document()?;
        let mut text = Text::new(&objects);
        let page_count = pages::visit(&objects, |page, resources| {
            let mark = before_page(&text);
            text.page(page, resources)?;
            after_page(&mut text, mark)
        })
        .ok_or_else(|| self.invalid_object())?;
        Ok((
            PdfValue::Document {
                version,
                page_count,
            },
            text.finish(),
        ))
    }
}

use crate::core::omni::errors::ConvertError;
use crate::core::omni::value::OmniValue;

pub(crate) fn parse_pdf_omni(input: &[u8]) -> Result<OmniValue, ConvertError> {
    let (doc, text) = crate::desktop::pdf::parser::PdfParser::new(input)
        .extract()
        .map_err(|error| {
            let pos = error.line_column(input);
            ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
        })?;
    Ok(summary(doc, text))
}

pub(crate) fn summary(doc: crate::desktop::pdf::PdfValue, text: String) -> OmniValue {
    let version = doc.version();
    let page_count = doc.page_count();

    let mut entries = Vec::new();
    entries.push((
        "version".to_owned(),
        OmniValue::String(format!("{}.{}", version.0, version.1)),
    ));
    entries.push((
        "page_count".to_owned(),
        OmniValue::Integer(page_count as i64),
    ));
    if !text.is_empty() {
        entries.push(("text".to_owned(), OmniValue::String(text)));
    }

    OmniValue::Map(entries)
}

pub(crate) fn validate_pdf_omni(input: &[u8]) -> Result<(), ConvertError> {
    crate::desktop::pdf::validate_pdf(input).map_err(|error| {
        let pos = error.line_column(input);
        ConvertError::parse(format!("{:?} at {}:{}", error.kind, pos.line, pos.column))
    })
}
