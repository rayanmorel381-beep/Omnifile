mod parser;
mod value;
mod writer;

pub use parser::{parse_request, parse_response};
pub use value::{HttpMessage, HttpRequest, HttpResponse};
pub use writer::{write_request, write_response};

use std::net::TcpListener;

pub fn serve(listener: TcpListener, page: &str) {
    super::server::serve(listener, page);
}

pub use super::server::{Request, Response, serve_with_route};
