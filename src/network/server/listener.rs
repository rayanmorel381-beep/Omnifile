use super::{
    request::Request,
    response::Response,
    router::{Handler, Router},
};
use std::io::{Read, Write};
use std::net::TcpListener;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkServer {
    Http,
    Dns,
    WebSocket,
}

const REGISTERED_PROTOCOLS: [NetworkServer; 3] = [
    NetworkServer::Http,
    NetworkServer::Dns,
    NetworkServer::WebSocket,
];

impl NetworkServer {
    pub const fn implemented(self) -> bool {
        matches!(self, Self::Http)
    }
}

pub fn serve(listener: TcpListener, page: &str) {
    serve_with_route(listener, page, |request| {
        (request.target == "/ping").then(|| empty(204, "No Content"))
    });
}

pub fn serve_with_route(
    listener: TcpListener,
    page: &str,
    route: impl Fn(&Request) -> Option<Response>,
) {
    if !REGISTERED_PROTOCOLS
        .iter()
        .any(|protocol| *protocol == NetworkServer::Http && protocol.implemented())
    {
        return;
    }
    let router = Router {
        path: "/".to_owned(),
        handler: PageHandler {
            body: page.as_bytes().to_vec(),
        },
    };
    for incoming in listener.incoming().take(64) {
        let Ok(mut stream) = incoming else { continue };
        let timeout = Some(std::time::Duration::from_secs(8));
        if stream.set_read_timeout(timeout).is_err() || stream.set_write_timeout(timeout).is_err() {
            continue;
        }
        let response = match read_request(&mut stream) {
            Ok(request) => router
                .dispatch(&request)
                .or_else(|| route(&request))
                .unwrap_or_else(|| empty(404, "Not Found")),
            Err(response) => response,
        };
        let mut header = format!("HTTP/1.1 {} {}\r\n", response.status, response.reason);
        for (name, value) in &response.headers {
            header.push_str(&format!("{name}: {value}\r\n"));
        }
        header.push_str(&format!(
            "Content-Length: {}\r\nConnection: close\r\n\r\n",
            response.body.len()
        ));
        if stream
            .write_all(header.as_bytes())
            .and_then(|()| stream.write_all(&response.body))
            .is_err()
        {
            continue;
        }
    }
}

fn empty(status: u16, reason: &str) -> Response {
    Response {
        status,
        reason: reason.into(),
        headers: Vec::new(),
        body: Vec::new(),
    }
}

fn read_request(stream: &mut impl Read) -> Result<Request, Response> {
    const MAX_HEADERS: usize = 32 * 1024;
    const MAX_BODY: usize = 16 * 1024 * 1024;
    let bad = || empty(400, "Bad Request");
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 8192];
    let end = loop {
        let start = bytes.len().saturating_sub(3);
        let Ok(size) = stream.read(&mut chunk) else {
            return Err(bad());
        };
        if size == 0 {
            return Err(bad());
        }
        bytes.extend_from_slice(&chunk[..size]);
        if let Some(pos) = bytes[start..].windows(4).position(|w| w == b"\r\n\r\n") {
            break start + pos + 4;
        }
        if bytes.len() >= MAX_HEADERS {
            return Err(empty(431, "Headers Too Large"));
        }
    };
    if end > MAX_HEADERS {
        return Err(empty(431, "Headers Too Large"));
    }
    let Ok(parsed) = crate::network::http::parse_request(&bytes[..end]) else {
        return Err(bad());
    };
    let mut request = Request {
        method: parsed.method,
        target: parsed.target,
        headers: parsed.headers,
        body: Vec::new(),
    };
    let mut seen = std::collections::HashSet::new();
    for (name, value) in &request.headers {
        let key = name.to_ascii_lowercase();
        if key == "transfer-encoding"
            || value.contains(['\r', '\n', '\0'])
            || ((matches!(
                key.as_str(),
                "host" | "origin" | "content-length" | "content-type"
            ) || key.starts_with("x-omnifile-"))
                && !seen.insert(key))
        {
            return Err(bad());
        }
    }
    let Ok(length) = request
        .header("Content-Length")
        .unwrap_or("0")
        .parse::<usize>()
    else {
        return Err(bad());
    };
    if length > MAX_BODY {
        return Err(empty(413, "Payload Too Large"));
    }
    let received = &bytes[end..];
    if received.len() > length {
        return Err(bad());
    }
    request.body.resize(length, 0);
    request.body[..received.len()].copy_from_slice(received);
    if stream
        .read_exact(&mut request.body[received.len()..])
        .is_err()
    {
        return Err(bad());
    }
    Ok(request)
}

struct PageHandler {
    body: Vec<u8>,
}
impl Handler for PageHandler {
    fn handle(&self, _request: &Request) -> Response {
        Response {
            status: 200,
            reason: "OK".into(),
            headers: vec![("Content-Type".into(), "text/html; charset=utf-8".into())],
            body: self.body.clone(),
        }
    }
}
