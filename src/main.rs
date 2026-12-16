#[cfg(feature = "http")]
mod web;

use omnifile::api::{Format, convert};
use std::env;
use std::fs;
use std::io::Write;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, ExitCode};

struct CliRequest {
    input_bytes: Vec<u8>,
    input_preview: String,
    from: Format,
    to: Format,
    title: String,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("omnifile error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();

    if matches!(args.get(1).map(String::as_str), Some("-h") | Some("--help")) {
        write_stdout(usage(args.first().map(String::as_str).unwrap_or("omnifile")).as_bytes())
            .map_err(|e| format!("cannot write help: {e}"))?;
        return Ok(());
    }

    if args.get(1).is_some_and(|arg| arg == "--stream-txt") {
        let [_, _, source] = args.as_slice() else {
            return Err("--stream-txt expects a file path or - for stdin".into());
        };
        #[cfg(not(feature = "txt"))]
        {
            let _ = source;
            return Err("--stream-txt requires the txt feature".into());
        }
        #[cfg(feature = "txt")]
        {
            if source == "-" {
                return stream_txt(std::io::stdin().lock());
            }
            let file =
                fs::File::open(source).map_err(|error| format!("cannot read {source}: {error}"))?;
            return stream_txt(std::io::BufReader::new(file));
        }
    }

    if args.get(1).is_some_and(|arg| arg == "--serve") {
        if args.len() != 2 {
            return Err("--serve takes no additional arguments".into());
        }
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        let addr = listener.local_addr().map_err(|e| e.to_string())?;
        let page = render_page("Omnifile", "", "", Format::Json, Format::Json);
        println!("http://{addr}");
        serve_http(listener, &page)?;
        return Ok(());
    }

    let mut args = args;
    let compact = args.get(1).is_some_and(|arg| arg == "--compact");
    if compact {
        args.remove(1);
    }
    let languages = if args.get(1).is_some_and(|arg| arg == "--ocr") {
        if args.len() < 4 {
            return Err("--ocr requires a language and a PDF path".to_owned());
        }
        args.remove(1);
        Some(args.remove(1))
    } else {
        None
    };
    let request = parse_cli(&args)?;
    let output_bytes = convert_request(&request, languages.as_deref())?;
    #[cfg(feature = "json")]
    let output_bytes = if request.to == Format::Json && !compact {
        omnifile::desktop::json::pretty_json(&output_bytes)
            .map_err(|error| format!("cannot format JSON output: {:?}", error.kind))?
    } else {
        output_bytes
    };
    let append_newline = request.to.is_text() && request.to != Format::Txt && !request.to.is_code();
    if !should_launch_browser() || request.to.is_binary() {
        write_stdout_with_newline(&output_bytes, append_newline)
            .map_err(|e| format!("cannot write output: {e}"))?;
        return Ok(());
    }

    let output = String::from_utf8(output_bytes)
        .map_err(|_| "rendered output is not valid UTF-8".to_owned())?;

    let listener =
        TcpListener::bind("127.0.0.1:0").map_err(|e| format!("cannot bind local server: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("cannot determine local address: {e}"))?
        .port();
    let addr = format!("http://127.0.0.1:{port}");

    let page = render_page(
        &request.title,
        &request.input_preview,
        &output,
        request.from,
        request.to,
    );

    eprintln!("omnifile runtime → {addr}");

    if !try_open_browser(&addr) {
        eprintln!("browser launch unavailable; printing converted output instead.");
        write_stdout_with_newline(output.as_bytes(), append_newline)
            .map_err(|e| format!("cannot write output: {e}"))?;
        return Ok(());
    }

    serve_http(listener, &page)?;
    eprintln!("omnifile runtime stopped.");
    Ok(())
}

#[cfg(feature = "http")]
fn serve_http(listener: TcpListener, page: &str) -> Result<(), String> {
    let addr = listener.local_addr().map_err(|error| error.to_string())?;
    omnifile::network::http::serve_with_route(listener, page, |request| web::route(request, addr));
    Ok(())
}

#[cfg(not(feature = "http"))]
fn serve_http(_listener: TcpListener, _page: &str) -> Result<(), String> {
    Err("HTTP serving requires the http feature".to_owned())
}

#[cfg(feature = "txt")]
fn stream_txt<R: std::io::BufRead>(reader: R) -> Result<(), String> {
    let mut stdout = std::io::stdout().lock();
    for line in omnifile::api::read_txt_lines(reader) {
        let line = line.map_err(|error| error.to_string())?;
        stdout
            .write_all(line.as_bytes())
            .map_err(|error| format!("cannot write output: {error}"))?;
    }
    stdout
        .flush()
        .map_err(|error| format!("cannot flush output: {error}"))
}

fn convert_request(request: &CliRequest, languages: Option<&str>) -> Result<Vec<u8>, String> {
    if let Some(languages) = languages {
        if request.from != Format::Pdf {
            return Err("--ocr requires PDF input".to_owned());
        }
        #[cfg(feature = "pdf")]
        return omnifile::api::convert_pdf_with_ocr(&request.input_bytes, request.to, languages)
            .map_err(|e| format!("conversion failed: {e}"));
        #[cfg(not(feature = "pdf"))]
        {
            let _ = languages;
            return Err("--ocr requires PDF support (--features pdf)".to_owned());
        }
    }
    convert(request.from, request.to, &request.input_bytes)
        .map_err(|e| format!("conversion failed: {e}"))
}

fn usage(program: &str) -> String {
    let known = Format::ALL.map(Format::as_str).join(", ");
    format!(
        "Usage:\n  {program}\n  {program} --serve\n  {program} --stream-txt <input-path|->\n  {program} [--compact] <input-path> [from-format] [to-format]\n  {program} [--compact] --ocr <languages> <input-path> [from-format] [to-format]\n\nKnown formats (not all codecs are implemented): {known}\n"
    )
}

fn parse_cli(args: &[String]) -> Result<CliRequest, String> {
    let default_json = br#"{"title":"omnifile demo","formats":["csv","html","ini","json","markdown","pdf","toml","xml","yaml"],"version":"0.0.1"}"#;
    if args.len() >= 2 {
        let input_path = &args[1];
        let from = if args.len() >= 3 {
            parse_format(&args[2]).ok_or_else(|| format!("unknown format: {}", args[2]))?
        } else {
            detect_format_from_path(input_path).unwrap_or(Format::Json)
        };
        let to = if args.len() >= 4 {
            parse_format(&args[3]).ok_or_else(|| format!("unknown format: {}", args[3]))?
        } else {
            Format::Html
        };
        let input_bytes =
            fs::read(input_path).map_err(|e| format!("cannot read {}: {}", input_path, e))?;
        let title = Path::new(input_path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Omnifile")
            .to_string();
        Ok(CliRequest {
            input_preview: preview_input(&input_bytes, from),
            input_bytes,
            from,
            to,
            title,
        })
    } else {
        let input_bytes = default_json.to_vec();
        Ok(CliRequest {
            input_preview: String::from_utf8_lossy(&input_bytes).into_owned(),
            input_bytes,
            from: Format::Json,
            to: Format::Html,
            title: "Omnifile".to_string(),
        })
    }
}

fn preview_input(raw: &[u8], from: Format) -> String {
    if from.is_binary() {
        return format!("<binary {} input: {} bytes>", from.as_str(), raw.len());
    }
    match std::str::from_utf8(raw) {
        Ok(text) => text.to_owned(),
        Err(_) => String::from_utf8_lossy(raw).into_owned(),
    }
}

fn write_stdout(bytes: &[u8]) -> std::io::Result<()> {
    write_stdout_with_newline(bytes, true)
}

fn write_stdout_with_newline(bytes: &[u8], add_newline: bool) -> std::io::Result<()> {
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(bytes)?;
    if add_newline && !bytes.ends_with(b"\n") {
        stdout.write_all(b"\n")?;
    }
    stdout.flush()
}

fn should_launch_browser() -> bool {
    if env::var_os("OMNIFILE_NO_BROWSER").is_some() {
        return false;
    }

    #[cfg(target_os = "linux")]
    {
        env::var_os("DISPLAY").is_some() || env::var_os("WAYLAND_DISPLAY").is_some()
    }

    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

fn try_open_browser(addr: &str) -> bool {
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open").arg(addr).spawn().is_ok()
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(addr).spawn().is_ok()
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", addr])
            .spawn()
            .is_ok()
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = addr;
        false
    }
}

fn render_page(title: &str, input: &str, output: &str, from: Format, to: Format) -> String {
    let bootstrap = format!(
        "<script>window.__omniBootstrap={{input:'{}',output:'{}',from:'{}',to:'{}',pdf:{}}};window.addEventListener('beforeunload',()=>navigator.sendBeacon('/shutdown'));setInterval(()=>fetch('/ping'),5000);</script>",
        escape_js(input),
        escape_js(output),
        format_to_id(from),
        format_to_id(to),
        cfg!(all(feature = "http", feature = "pdf")),
    );

    match load_template() {
        Ok(template) => render_page_from_template(&template, title, &bootstrap),
        Err(_) => render_fallback_page(title, input, output, from, to),
    }
}

fn load_template() -> std::io::Result<String> {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/template/template.html");
    fs::read_to_string(path)
}

fn render_page_from_template(template: &str, title: &str, bootstrap: &str) -> String {
    let result = template
        .replace("{{TITLE}}", &escape(title))
        .replace("{{CONTENT}}", "")
        .replace("{{PDF_IMAGES}}", include_str!("../template/pdf_images.js"))
        .replace("{{PDF_BRIDGE}}", include_str!("../template/pdf_bridge.js"));

    match result.rfind("</body>") {
        Some(pos) => {
            let mut out = String::with_capacity(result.len() + bootstrap.len());
            out.push_str(&result[..pos]);
            out.push_str(bootstrap);
            out.push_str(&result[pos..]);
            out
        }
        None => {
            let mut out = result;
            out.push_str(bootstrap);
            out
        }
    }
}

fn render_fallback_page(
    title: &str,
    input: &str,
    output: &str,
    from: Format,
    to: Format,
) -> String {
    format!(
        concat!(
            "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\">",
            "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">",
            "<title>{}</title><style>",
            "body{{font-family:system-ui,sans-serif;margin:2rem;line-height:1.5;background:#0b1020;color:#e5e7eb;}}",
            "h1,h2{{margin-bottom:.5rem;}}section{{margin:1.5rem 0;}}",
            "pre{{white-space:pre-wrap;word-break:break-word;background:#111827;padding:1rem;border-radius:.75rem;}}",
            ".meta{{color:#93c5fd;font-weight:600;}}",
            "</style></head><body><h1>{}</h1><p class=\"meta\">{} → {}</p>",
            "<section><h2>Input</h2><pre>{}</pre></section>",
            "<section><h2>Output</h2><pre>{}</pre></section>",
            "</body></html>"
        ),
        escape(title),
        escape(title),
        format_to_id(from),
        format_to_id(to),
        escape(input),
        escape(output),
    )
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn escape_js(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace("</", "<\\/")
}

fn parse_format(s: &str) -> Option<Format> {
    Format::from_extension(s)
}

fn detect_format_from_path(path: &str) -> Option<Format> {
    Format::from_path(Path::new(path))
}

fn format_to_id(f: Format) -> &'static str {
    f.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_file_path(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        env::temp_dir().join(format!("omnifile-{name}-{unique}.tmp"))
    }

    #[test]
    fn parse_cli_reads_binary_pdf_inputs() {
        let path = temp_file_path("binary-pdf");
        let raw = b"%PDF-1.7\n%\xFF\xFE\xF0\n".to_vec();
        fs::write(&path, &raw).unwrap();

        let args = vec![
            "omnifile".to_owned(),
            path.to_string_lossy().into_owned(),
            "pdf".to_owned(),
            "html".to_owned(),
        ];

        let request = parse_cli(&args).unwrap();
        assert_eq!(request.input_bytes, raw);
        assert_eq!(request.from, Format::Pdf);
        assert_eq!(request.to, Format::Html);
        assert!(request.input_preview.contains("binary pdf input"));

        let _ = fs::remove_file(path);
    }

    #[test]
    fn fallback_page_contains_converted_sections() {
        let page = render_fallback_page(
            "Demo",
            "{\"ok\":true}",
            "<p>ok</p>",
            Format::Json,
            Format::Html,
        );

        assert!(page.contains("<!DOCTYPE html>"));
        assert!(page.contains("json → html"));
        assert!(page.contains("&quot;ok&quot;"));
        assert!(page.contains("&lt;p&gt;ok&lt;/p&gt;"));
    }

    #[test]
    fn render_page_includes_runtime_bootstrap() {
        let page = render_page(
            "Demo",
            "{\"ok\":true}",
            "<p>ok</p>",
            Format::Json,
            Format::Html,
        );

        assert!(page.contains("<!DOCTYPE html>"));
        assert!(page.contains("window.__omniBootstrap"));
        assert!(page.contains("from:'json'"));
        assert!(page.contains("to:'html'"));
    }
}
