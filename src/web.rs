use omnifile::network::http::{Request, Response};
use std::net::SocketAddr;

fn reply(status: u16, reason: &str, mime: &str, body: Vec<u8>) -> Response {
    Response {
        status,
        reason: reason.into(),
        headers: vec![
            ("Content-Type".into(), mime.into()),
            ("X-Content-Type-Options".into(), "nosniff".into()),
        ],
        body,
    }
}

fn error(status: u16, reason: &str) -> Response {
    reply(
        status,
        reason,
        "text/plain; charset=utf-8",
        reason.as_bytes().to_vec(),
    )
}

pub fn route(request: &Request, addr: SocketAddr) -> Option<Response> {
    if request.target == "/ping" {
        return Some(reply(204, "No Content", "text/plain", Vec::new()));
    }
    if request.target != "/api/pdf" {
        return None;
    }
    if request.method != "POST" {
        return Some(error(405, "Method Not Allowed"));
    }
    if !addr.ip().is_loopback()
        || request.header("Host") != Some(addr.to_string().as_str())
        || request.header("Origin") != Some(format!("http://{addr}").as_str())
        || request.header("X-Omnifile-Request") != Some("pdf")
    {
        return Some(error(403, "Forbidden"));
    }
    #[cfg(not(feature = "pdf"))]
    {
        None
    }
    #[cfg(feature = "pdf")]
    {
        Some(pdf::handle(request).unwrap_or_else(|response| response))
    }
}

#[cfg(feature = "pdf")]
mod pdf {
    use super::{Request, Response, error, reply};
    use omnifile::api::{
        ConvertError, Format, PdfImageAsset, conversion_image_references, convert,
        convert_pdf_with_ocr, convert_with_pdf_images,
    };

    fn invalid() -> Response {
        error(400, "Bad Request")
    }
    fn conversion_error(cause: ConvertError) -> Response {
        reply(
            422,
            "Unprocessable Content",
            "text/plain; charset=utf-8",
            cause.to_string().into_bytes(),
        )
    }

    pub(super) fn handle(request: &Request) -> Result<Response, Response> {
        if request.header("Content-Type") != Some("application/octet-stream") {
            return Err(error(415, "Unsupported Media Type"));
        }
        let format = |name| {
            request
                .header(name)
                .and_then(super::super::parse_format)
                .ok_or_else(invalid)
        };
        let from = format("X-Omnifile-From")?;
        let to = format("X-Omnifile-To")?;
        if from != Format::Pdf && to != Format::Pdf {
            return Err(invalid());
        }
        let input = request.body.as_slice();
        let data = match (
            request.header("X-Omnifile-Images"),
            request.header("X-Omnifile-Ocr"),
        ) {
            (Some("list"), None) => {
                let refs =
                    conversion_image_references(from, to, input).map_err(conversion_error)?;
                return Ok(reply(200, "OK", "application/json", image_list(&refs)));
            }
            (Some("bundle"), None) => {
                let (source, assets) = bundle(input).ok_or_else(invalid)?;
                convert_with_pdf_images(from, to, source, &assets)
            }
            (None, Some(languages)) if from == Format::Pdf => {
                convert_pdf_with_ocr(input, to, languages)
            }
            (None, None) => convert(from, to, input),
            (Some(..), ..) | (None, Some(..)) => return Err(invalid()),
        }
        .map_err(conversion_error)?;
        let mime = if to == Format::Pdf {
            "application/pdf"
        } else if to == Format::Json {
            "application/json"
        } else if to.is_text() {
            "text/plain; charset=utf-8"
        } else {
            "application/octet-stream"
        };
        Ok(reply(200, "OK", mime, data))
    }

    fn image_list(refs: &[String]) -> Vec<u8> {
        let mut out = String::from("[");
        for (index, path) in refs.iter().enumerate() {
            if index != 0 {
                out.push(',');
            }
            out.push('"');
            for ch in path.chars() {
                match ch {
                    '"' | '\\' => {
                        out.push('\\');
                        out.push(ch);
                    }
                    '\0'..='\u{1f}' => out.push_str(&format!("\\u{:04x}", ch as u32)),
                    other => out.push(other),
                }
            }
            out.push('"');
        }
        out.push(']');
        out.into_bytes()
    }

    fn bundle<'a>(mut bytes: &'a [u8]) -> Option<(&'a [u8], Vec<PdfImageAsset<'a>>)> {
        fn take<'a>(input: &mut &'a [u8], size: usize) -> Option<&'a [u8]> {
            let (item, rest) = input.split_at_checked(size)?;
            *input = rest;
            Some(item)
        }
        fn number(input: &mut &[u8]) -> Option<usize> {
            Some(u32::from_be_bytes(take(input, 4)?.try_into().ok()?) as usize)
        }
        let size = number(&mut bytes)?;
        let count = number(&mut bytes)?;
        if count > 32 {
            return None;
        }
        let source = take(&mut bytes, size)?;
        let mut assets = Vec::with_capacity(count);
        while assets.len() < count {
            let path_len = number(&mut bytes)?;
            let jpeg_len = number(&mut bytes)?;
            if path_len > 16384 || jpeg_len > 4 * 1024 * 1024 {
                return None;
            }
            let path = std::str::from_utf8(take(&mut bytes, path_len)?).ok()?;
            let jpeg = take(&mut bytes, jpeg_len)?;
            assets.push(PdfImageAsset { source: path, jpeg });
        }
        bytes.is_empty().then_some((source, assets))
    }
}
