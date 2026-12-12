use std::io::{Read, Write};

use super::{
    request::Request,
    server::{TEXT, reply},
};

pub(super) fn handle(req: &Request, host: &str, reader: &mut impl Read, writer: &mut impl Write) {
    if !req.same_origin(host) || req.header("x-omnifile-request") != Some("pdf") {
        reply(
            writer,
            "403 Forbidden",
            TEXT,
            b"Open the Omnifile local page",
        );
        return;
    }
    #[cfg(feature = "pdf")]
    {
        match convert(req, reader) {
            Ok((media, bytes)) => reply(writer, "200 OK", media, &bytes),
            Err((status, error)) => reply(writer, status, TEXT, error.as_bytes()),
        }
    }
    #[cfg(not(feature = "pdf"))]
    {
        let _ = reader;
        reply(writer, "404 Not Found", TEXT, b"PDF disabled in this build");
    }
}

#[cfg(feature = "pdf")]
fn convert(
    req: &Request,
    reader: &mut impl Read,
) -> Result<(&'static str, Vec<u8>), (&'static str, String)> {
    use omnifile::api::{self, Format};
    use std::time::{Duration, Instant};

    const LIMIT: usize = 16 * 1024 * 1024;
    let bad = |error: &str| ("400 Bad Request", error.to_owned());
    let invalid =
        |error: omnifile::api::ConvertError| ("422 Unprocessable Content", error.to_string());
    if req.header("transfer-encoding").is_some()
        || req.header("content-type") != Some("application/octet-stream")
    {
        return Err(bad("PDF conversion requires a binary body and its length"));
    }
    let len = req
        .header("content-length")
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .ok_or_else(|| bad("Missing or invalid content length"))?;
    if len > LIMIT {
        return Err((
            "413 Content Too Large",
            "Maximum input size is 16 MiB".into(),
        ));
    }

    let format = |name| {
        req.header(name)
            .and_then(Format::from_extension)
            .ok_or_else(|| bad("Unknown format"))
    };
    let from = format("x-omnifile-from")?;
    let to = format("x-omnifile-to")?;
    if from != Format::Pdf && to != Format::Pdf {
        return Err(bad("Select PDF as input or output"));
    }
    let ocr = req.header("x-omnifile-ocr");
    if ocr.is_some() && (from != Format::Pdf || to == Format::Pdf) {
        return Err(bad("OCR requires PDF input and a non-PDF output"));
    }
    let mut input = vec![0; len];
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut total = 0;
    while total < len {
        if Instant::now() >= deadline {
            return Err(("408 Request Timeout", "PDF upload timed out".into()));
        }
        let received = reader
            .read(&mut input[total..])
            .map_err(|_| bad("Incomplete request body"))?;
        if received == 0 {
            return Err(bad("Incomplete request body"));
        }
        total += received;
    }

    if let Some(mode) = req.header("x-omnifile-images") {
        if from != Format::Markdown || to != Format::Pdf || ocr.is_some() {
            return Err(bad("Image bundles are only supported for Markdown to PDF"));
        }
        return super::pdf_images::prepare(&input, mode).map_err(invalid);
    }
    let out = if let Some(languages) = ocr {
        api::convert_pdf_with_ocr(&input, to, languages).map_err(invalid)?
    } else {
        api::convert(from, to, &input).map_err(invalid)?
    };
    Ok((
        if to == Format::Pdf {
            "application/pdf"
        } else {
            TEXT
        },
        out,
    ))
}
