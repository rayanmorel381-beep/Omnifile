use super::value::{HttpRequest, HttpResponse};

fn split(input: &[u8]) -> Result<(&str, &[u8]), String> {
    let marker = input
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("missing HTTP header terminator")?;
    let head = std::str::from_utf8(&input[..marker]).map_err(|_| "HTTP headers are not UTF-8")?;
    Ok((head, &input[marker + 4..]))
}

fn headers(lines: &[&str]) -> Result<Vec<(String, String)>, String> {
    lines
        .iter()
        .map(|line| {
            let (name, value) = line.split_once(':').ok_or("malformed HTTP header")?;
            if name.is_empty()
                || !name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
            {
                return Err("invalid HTTP header name".into());
            }
            Ok((name.to_owned(), value.trim().to_owned()))
        })
        .collect()
}

pub fn parse_request(input: &[u8]) -> Result<HttpRequest, String> {
    let (head, body) = split(input)?;
    let mut lines = head.split("\r\n");
    let first = lines.next().ok_or("missing HTTP request line")?;
    let mut parts = first.split_whitespace();
    let method = parts.next().ok_or("missing HTTP method")?;
    let target = parts.next().ok_or("missing HTTP target")?;
    let version = parts.next().ok_or("missing HTTP version")?;
    if parts.next().is_some() || !version.starts_with("HTTP/") {
        return Err("invalid HTTP request line".into());
    }
    Ok(HttpRequest {
        method: method.to_owned(),
        target: target.to_owned(),
        version: version.to_owned(),
        headers: headers(&lines.collect::<Vec<_>>())?,
        body: body.to_vec(),
    })
}

pub fn parse_response(input: &[u8]) -> Result<HttpResponse, String> {
    let (head, body) = split(input)?;
    let mut lines = head.split("\r\n");
    let first = lines.next().ok_or("missing HTTP status line")?;
    let mut parts = first.splitn(3, ' ');
    let version = parts.next().ok_or("missing HTTP version")?;
    let status = parts
        .next()
        .ok_or("missing HTTP status")?
        .parse()
        .map_err(|_| "invalid HTTP status")?;
    let reason = parts.next().unwrap_or_default().to_owned();
    if !version.starts_with("HTTP/") {
        return Err("invalid HTTP status line".into());
    }
    Ok(HttpResponse {
        version: version.to_owned(),
        status,
        reason,
        headers: headers(&lines.collect::<Vec<_>>())?,
        body: body.to_vec(),
    })
}
