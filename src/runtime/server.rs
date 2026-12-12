use std::{
    io::{BufReader, Write},
    net::{TcpListener, TcpStream},
    time::{Duration, Instant},
};

use super::{pdf, request::Request};

pub(crate) fn serve(listener: TcpListener, page: &str) {
    let Ok(host) = listener.local_addr().map(|addr| addr.to_string()) else {
        return;
    };
    if listener.set_nonblocking(true).is_err() {
        return;
    }
    let mut last_activity = Instant::now();
    let mut shutdown_at: Option<Instant> = None;
    loop {
        match listener.accept() {
            Ok((mut stream, _)) => {
                if stream.set_nonblocking(false).is_err()
                    || stream
                        .set_read_timeout(Some(Duration::from_secs(5)))
                        .is_err()
                    || stream
                        .set_write_timeout(Some(Duration::from_secs(5)))
                        .is_err()
                {
                    continue;
                }
                last_activity = Instant::now();
                match handle(&mut stream, page, &host) {
                    Event::Page => shutdown_at = None,
                    Event::Shutdown => shutdown_at = Some(Instant::now()),
                    Event::Other => {}
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if shutdown_at.is_some_and(|t| t.elapsed() > Duration::from_secs(2))
                    || last_activity.elapsed() > Duration::from_secs(300)
                {
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(_) => break,
        }
    }
}

enum Event {
    Page,
    Shutdown,
    Other,
}

fn handle(stream: &mut TcpStream, page: &str, host: &str) -> Event {
    let Ok(mut writer) = stream.try_clone() else {
        return Event::Other;
    };
    let mut reader = BufReader::new(stream);
    let Some(req) = Request::read(&mut reader) else {
        reply(
            &mut writer,
            "400 Bad Request",
            TEXT,
            b"Invalid HTTP request",
        );
        return Event::Other;
    };
    if !req.local(host) {
        reply(&mut writer, "403 Forbidden", TEXT, b"Invalid local host");
        return Event::Other;
    }
    match (req.method.as_str(), req.target.as_str()) {
        ("GET", "/") => {
            reply(
                &mut writer,
                "200 OK",
                "text/html; charset=utf-8",
                page.as_bytes(),
            );
            return Event::Page;
        }
        ("GET", "/ping") => reply(&mut writer, "200 OK", TEXT, b"pong"),
        ("POST", "/shutdown") if req.same_origin(host) => {
            reply(&mut writer, "200 OK", TEXT, b"bye");
            return Event::Shutdown;
        }
        ("POST", "/api/pdf") => pdf::handle(&req, host, &mut reader, &mut writer),
        _ => reply(&mut writer, "404 Not Found", TEXT, b"Not found"),
    }
    Event::Other
}

pub(super) const TEXT: &str = "text/plain; charset=utf-8";

pub(super) fn reply(writer: &mut impl Write, status: &str, media: &str, body: &[u8]) {
    if write!(
        writer,
        "HTTP/1.1 {status}\r\nContent-Type: {media}\r\nContent-Length: {}\r\n\
        Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .is_ok()
    {
        let _ = writer.write_all(body).and_then(|_| writer.flush());
    }
}
