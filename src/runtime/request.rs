use std::{
    collections::BTreeMap,
    io::{BufRead, Read},
};

const MAX_HEADERS: usize = 8192;

pub(super) struct Request {
    pub(super) method: String,
    pub(super) target: String,
    headers: BTreeMap<String, String>,
}

impl Request {
    pub(super) fn read(input: &mut impl BufRead) -> Option<Self> {
        let mut bounded = input.take(MAX_HEADERS as u64);
        let mut line = String::new();
        if bounded.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let mut parts = line.split_whitespace();
        let method = parts.next()?.to_owned();
        let target = parts.next()?.to_owned();
        if parts.next()? != "HTTP/1.1" || parts.next().is_some() {
            return None;
        }
        let mut headers = BTreeMap::new();
        loop {
            line.clear();
            if bounded.read_line(&mut line).ok()? == 0 {
                return None;
            }
            if line == "\r\n" {
                break;
            }
            let (name, value) = line.strip_suffix("\r\n")?.split_once(':')?;
            if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
                return None;
            }
            if headers
                .insert(name.to_ascii_lowercase(), value.trim().to_owned())
                .is_some()
            {
                return None;
            }
        }
        Some(Self {
            method,
            target,
            headers,
        })
    }

    pub(super) fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }

    pub(super) fn local(&self, host: &str) -> bool {
        self.header("host") == Some(host)
    }

    pub(super) fn same_origin(&self, host: &str) -> bool {
        self.header("origin")
            .and_then(|origin| origin.strip_prefix("http://"))
            == Some(host)
    }
}
