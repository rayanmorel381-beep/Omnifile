#![cfg(feature = "http")]

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    process::{Child, Command, Stdio},
    time::Duration,
};

struct Server {
    process: Child,
    addr: String,
}

impl Server {
    fn start() -> Self {
        let mut process = Command::new(env!("CARGO_BIN_EXE_omnifile"))
            .arg("--serve")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut address = String::new();
        BufReader::new(process.stdout.take().unwrap())
            .read_line(&mut address)
            .unwrap();
        Self {
            process,
            addr: address.trim().strip_prefix("http://").unwrap().to_owned(),
        }
    }

    fn send(&self, method: &str, path: &str, headers: &str, body: &[u8]) -> (String, Vec<u8>) {
        let mut socket = TcpStream::connect(&self.addr).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(8)))
            .unwrap();
        write!(
            socket,
            "{method} {path} HTTP/1.1\r\nHost: {}\r\n{headers}Content-Length: {}\r\n\r\n",
            self.addr,
            body.len()
        )
        .unwrap();
        socket.write_all(body).unwrap();
        let mut response = Vec::new();
        socket.read_to_end(&mut response).unwrap();
        let split = response.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        (
            String::from_utf8(response[..split].to_vec()).unwrap(),
            response[split + 4..].to_vec(),
        )
    }

    fn pdf(&self, from: &str, to: &str, body: &[u8]) -> (String, Vec<u8>) {
        let headers = format!(
            "Origin: http://{}\r\nX-Omnifile-Request: pdf\r\n\
            Content-Type: application/octet-stream\r\nX-Omnifile-From: {from}\r\nX-Omnifile-To: {to}\r\n",
            self.addr
        );
        self.send("POST", "/api/pdf", &headers, body)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

#[test]
fn pdf_route_matches_build_capability() {
    let server = Server::start();
    let (headers, page) = server.send("GET", "/", "", b"");
    assert!(headers.starts_with("HTTP/1.1 200"));
    let page = String::from_utf8(page).unwrap();
    assert!(page.contains(if cfg!(feature = "pdf") {
        "pdf:true"
    } else {
        "pdf:false"
    }));
    assert!(!page.contains("{{PDF_BRIDGE}}"));
    #[cfg(feature = "json")]
    let (headers, pdf) = server.pdf("json", "pdf", r#"{"message":"Café à Paris"}"#.as_bytes());
    #[cfg(not(feature = "json"))]
    let (headers, pdf) = server.pdf("markdown", "pdf", "Café à Paris".as_bytes());
    if cfg!(feature = "pdf") {
        assert!(headers.starts_with("HTTP/1.1 200"));
        assert!(headers.contains("Content-Type: application/pdf"));
        assert!(pdf.starts_with(b"%PDF-"));
        #[cfg(feature = "json")]
        {
            let (headers, json) = server.pdf("pdf", "json", &pdf);
            assert!(headers.starts_with("HTTP/1.1 200"));
            assert!(String::from_utf8(json).unwrap().contains("Café à Paris"));
        }
        let (headers, unchanged) = server.pdf("pdf", "pdf", &pdf);
        assert!(headers.starts_with("HTTP/1.1 200"));
        assert_eq!(unchanged, pdf);
    } else {
        assert!(headers.starts_with("HTTP/1.1 404"));
    }
}

#[test]
fn pdf_route_requires_a_local_browser_origin() {
    let server = Server::start();
    let (headers, _) = server.send("POST", "/api/pdf", "X-Omnifile-Request: pdf\r\n", b"");
    assert!(headers.starts_with("HTTP/1.1 403"));
}

#[cfg(feature = "pdf")]
#[test]
fn markdown_images_use_the_same_engine_as_the_rust_api() {
    use omnifile::api::{Format, PdfImageAsset, convert_with_pdf_images};
    let server = Server::start();
    let source = b"# Example\n\n![Embedded](local.jpg)\n";
    let key = b"local.jpg";
    let jpeg = include_bytes!("fixtures/layout.jpg");
    let headers = |mode: &str| {
        format!(
            "Origin: http://{}\r\nX-Omnifile-Request: pdf\r\n\
        Content-Type: application/octet-stream\r\nX-Omnifile-From: markdown\r\n\
        X-Omnifile-To: pdf\r\nX-Omnifile-Images: {mode}\r\n",
            server.addr
        )
    };
    let (meta, listed) = server.send("POST", "/api/pdf", &headers("list"), source);
    assert!(meta.starts_with("HTTP/1.1 200"));
    assert_eq!(listed, br#"["local.jpg"]"#);
    let mut body = Vec::new();
    body.extend_from_slice(&(source.len() as u32).to_be_bytes());
    body.extend_from_slice(&1u32.to_be_bytes());
    body.extend_from_slice(source);
    body.extend_from_slice(&(key.len() as u32).to_be_bytes());
    body.extend_from_slice(&(jpeg.len() as u32).to_be_bytes());
    body.extend_from_slice(key);
    body.extend_from_slice(jpeg);
    let (meta, pdf) = server.send("POST", "/api/pdf", &headers("bundle"), &body);
    assert!(meta.starts_with("HTTP/1.1 200"));
    let expected = convert_with_pdf_images(
        Format::Markdown,
        Format::Pdf,
        source,
        &[PdfImageAsset {
            source: "local.jpg",
            jpeg,
        }],
    )
    .unwrap();
    assert_eq!(pdf, expected);
    assert!(
        pdf.windows(b"/Subtype /Image".len())
            .any(|w| w == b"/Subtype /Image")
    );
}

#[test]
fn rejects_foreign_origin() {
    let server = Server::start();
    let response = server.send(
        "POST",
        "/api/pdf",
        "Origin: https://example.invalid\r\nX-Omnifile-Request: pdf\r\n",
        b"",
    );
    assert!(response.0.starts_with("HTTP/1.1 403"));
}

#[cfg(feature = "pdf")]
#[test]
fn reads_large_markdown_and_rejects_truncated_image_bundle() {
    let server = Server::start();
    let source = "A paragraph.\n\n".repeat(900) + "![end](last.jpg)";
    let headers = |mode: &str| {
        format!(
            "Origin: http://{}\r\nX-Omnifile-Request: pdf\r\nContent-Type: application/octet-stream\r\nX-Omnifile-From: markdown\r\nX-Omnifile-To: pdf\r\nX-Omnifile-Images: {mode}\r\n",
            server.addr
        )
    };
    let (meta, data) = server.send("POST", "/api/pdf", &headers("list"), source.as_bytes());
    assert!(meta.starts_with("HTTP/1.1 200"));
    assert_eq!(data, br#"["last.jpg"]"#);
    let response = server.send(
        "POST",
        "/api/pdf",
        &headers("bundle"),
        &[0, 0, 0, 3, 0, 0, 0, 1],
    );
    assert!(response.0.starts_with("HTTP/1.1 400"));
}
