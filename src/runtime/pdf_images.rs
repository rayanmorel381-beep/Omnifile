use omnifile::{
    api::{
        ConvertError, Format, PdfImageAsset, conversion_image_references, convert_with_pdf_images,
    },
    desktop::json::document,
};

pub(super) fn prepare(input: &[u8], mode: &str) -> Result<(&'static str, Vec<u8>), ConvertError> {
    match mode {
        "list" => {
            let refs = conversion_image_references(Format::Markdown, Format::Pdf, input)?;
            let bytes =
                document::to_vec(&refs).map_err(|e| ConvertError::structure(e.to_string()))?;
            Ok(("application/json", bytes))
        }
        "bundle" => {
            let (source, images) = bundle(input)
                .ok_or_else(|| ConvertError::parse("Invalid Markdown image bundle"))?;
            Ok((
                "application/pdf",
                convert_with_pdf_images(Format::Markdown, Format::Pdf, source, &images)?,
            ))
        }
        _ => Err(ConvertError::parse("Unknown Markdown image request")),
    }
}

fn bundle(mut input: &[u8]) -> Option<(&[u8], Vec<PdfImageAsset<'_>>)> {
    let source_len = integer(&mut input)?;
    let count = integer(&mut input)?;
    if count > 32 {
        return None;
    }
    let source = take(&mut input, source_len)?;
    let mut images = Vec::with_capacity(count);
    for _ in 0..count {
        let path_len = integer(&mut input)?;
        let jpeg_len = integer(&mut input)?;
        if path_len == 0 || path_len > 16 * 1024 || jpeg_len == 0 || jpeg_len > 4 * 1024 * 1024 {
            return None;
        }
        let path = std::str::from_utf8(take(&mut input, path_len)?).ok()?;
        let jpeg = take(&mut input, jpeg_len)?;
        if images.iter().any(|a: &PdfImageAsset<'_>| a.source == path) {
            return None;
        }
        images.push(PdfImageAsset { source: path, jpeg });
    }
    input.is_empty().then_some((source, images))
}

fn integer(input: &mut &[u8]) -> Option<usize> {
    Some(u32::from_be_bytes(take(input, 4)?.try_into().ok()?) as usize)
}

fn take<'a>(input: &mut &'a [u8], len: usize) -> Option<&'a [u8]> {
    let (a, b) = input.split_at_checked(len)?;
    *input = b;
    Some(a)
}
