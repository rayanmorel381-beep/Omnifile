use super::value::{HttpRequest, HttpResponse};

fn headers(out: &mut Vec<u8>, values: &[(String, String)]) {
    for (name, value) in values {
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(b": ");
        out.extend_from_slice(value.as_bytes());
        out.extend_from_slice(b"\r\n");
    }
}

pub fn write_request(request: &HttpRequest) -> Vec<u8> {
    let mut out = format!(
        "{} {} {}\r\n",
        request.method, request.target, request.version
    )
    .into_bytes();
    headers(&mut out, &request.headers);
    out.extend_from_slice(b"\r\n");
    out.extend_from_slice(&request.body);
    out
}

pub fn write_response(response: &HttpResponse) -> Vec<u8> {
    let mut out = format!(
        "{} {} {}\r\n",
        response.version, response.status, response.reason
    )
    .into_bytes();
    headers(&mut out, &response.headers);
    out.extend_from_slice(b"\r\n");
    out.extend_from_slice(&response.body);
    out
}
