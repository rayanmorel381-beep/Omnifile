use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub(super) fn run(
    tool: &str,
    command: &mut Command,
    input: &[u8],
    limit: u64,
    deadline: Instant,
) -> Result<Vec<u8>, String> {
    let deadline = deadline.min(Instant::now() + Duration::from_secs(30));
    if Instant::now() >= deadline {
        return Err("OCR time limit reached".to_owned());
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start {tool}: {e}"))?;
    let mut stdin = child.stdin.take().expect("piped stdin");
    let stdout = child.stdout.take().expect("piped stdout");
    let stderr = child.stderr.take().expect("piped stderr");

    let result = thread::scope(|scope| {
        let write = scope.spawn(move || stdin.write_all(input));
        let read = scope.spawn(move || read_limited(stdout, limit));
        let diagnostics = scope.spawn(move || read_limited(stderr, 64 * 1024));

        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status),
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
                Ok(None) => break Err(format!("{tool} exceeded the OCR time limit")),
                Err(error) => break Err(format!("cannot wait for {tool}: {error}")),
            }
        };
        if status.is_err() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let status = status?;
        let bytes = read
            .join()
            .map_err(|_| format!("{tool} output read failed"))?;
        let diagnostics = diagnostics
            .join()
            .ok()
            .and_then(Result::ok)
            .unwrap_or_default();
        let sent = write
            .join()
            .map_err(|_| format!("{tool} input write failed"))?;
        if !status.success() {
            return Err(format!(
                "{tool} failed ({status}): {}",
                String::from_utf8_lossy(&diagnostics)
                    .lines()
                    .next()
                    .unwrap_or("")
            ));
        }
        sent.map_err(|e| format!("cannot send input to {tool}: {e}"))?;
        bytes.map_err(|e| format!("cannot read {tool} output: {e}"))
    });
    result
}

fn read_limited(reader: impl Read, limit: u64) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(limit + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(std::io::Error::other("output size limit exceeded"));
    }
    Ok(bytes)
}
