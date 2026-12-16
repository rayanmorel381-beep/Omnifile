use super::{request::Request, response::Response};

pub trait Handler {
    fn handle(&self, request: &Request) -> Response;
}

pub struct Router<H> {
    pub path: String,
    pub handler: H,
}

impl<H: Handler> Router<H> {
    pub fn dispatch(&self, request: &Request) -> Option<Response> {
        (request.target == self.path).then(|| self.handler.handle(request))
    }
}
