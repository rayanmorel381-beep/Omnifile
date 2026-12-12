#![cfg(feature = "txt")]

use omnifile::api::{Format, OmniValue, convert, parse_bytes, strict_validate_bytes};
use std::process::Command;

#[test]
fn plain_utf8_keeps_its_bytes() {
    let source = "  Déjà vu\r\n→ fin".as_bytes();
    assert_eq!(Format::from_extension(".TXT"), Some(Format::Txt));
    assert_eq!(
        parse_bytes(Format::Txt, source).unwrap(),
        OmniValue::String(String::from_utf8(source.to_vec()).unwrap())
    );
    assert_eq!(convert(Format::Txt, Format::Txt, source).unwrap(), source);
    assert!(strict_validate_bytes(Format::Txt, b"abc\xff").is_err());
    assert_eq!(
        convert(Format::Markdown, Format::Txt, b"# Title\n\n**Hello**").unwrap(),
        b"Title\nHello\n"
    );
}

#[test]
fn cli_detects_txt_without_modifying_whitespace() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("omnifile-txt-{}.txt", std::process::id()));
    let source = b"  alpha\r\nbeta";
    std::fs::write(&path, source).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_omnifile"))
            .env("OMNIFILE_NO_BROWSER", "1")
            .arg(&path)
            .args(args)
            .output()
            .unwrap()
    };
    let auto = run(&[]);
    let txt = run(&["txt", "txt"]);
    std::fs::remove_file(path).unwrap();
    assert!(auto.status.success(), "{:?}", auto.stderr);
    assert!(String::from_utf8(auto.stdout).unwrap().contains("alpha"));
    assert!(txt.status.success(), "{:?}", txt.stderr);
    assert_eq!(txt.stdout, source);
}

#[cfg(feature = "desktop")]
#[test]
fn desktop_routes_all_advertised_formats() {
    for (ext, input) in [
        ("txt", "contenu"),
        ("csv", "name,value\nalpha,42\n"),
        ("html", "<p>alpha</p>"),
        ("ini", "[data]\nvalue=42\n"),
        ("json", "{\"value\":42}"),
        ("md", "# Alpha"),
        ("toml", "value = 42"),
        ("xml", "<item>42</item>"),
        ("yml", "value: 42"),
    ] {
        let format = Format::from_extension(ext).unwrap();
        assert!(parse_bytes(format, input.as_bytes()).is_ok(), "{ext}");
    }
}

#[cfg(not(feature = "pdf"))]
#[test]
fn pdf_is_not_enabled_by_text_profiles() {
    let error = parse_bytes(Format::Pdf, b"").unwrap_err();
    assert!(error.to_string().contains("PDF support is disabled"));
}

#[cfg(feature = "html")]
#[test]
fn txt_to_html_keeps_whitespace_and_does_not_interpret_markup() {
    let source = "\n  Déjà <b> & fin\n\n   suite";
    let out = convert(Format::Txt, Format::Html, source.as_bytes()).unwrap();
    let html = String::from_utf8(out).unwrap();
    assert!(html.contains("<pre><span>\n  Déjà &lt;b&gt; &amp; fin\n\n   suite</span></pre>"));
    assert!(convert(Format::Txt, Format::Html, b"before\0after").is_err());
    assert!(convert(Format::Txt, Format::Html, b"bad\xff").is_err());
}

#[cfg(feature = "toml")]
#[test]
fn txt_to_toml_preserves_the_original_as_a_single_string() {
    let source = "\u{feff}  texte \"cité\"\r\n\\chemin\t\n";
    let out = convert(Format::Txt, Format::Toml, source.as_bytes()).unwrap();
    assert_eq!(
        parse_bytes(Format::Toml, &out).unwrap(),
        OmniValue::Map(vec![(
            "text".to_owned(),
            OmniValue::String(source.to_owned())
        )])
    );
    assert!(convert(Format::Txt, Format::Toml, b"bad\xff").is_err());
}

#[cfg(feature = "pdf")]
#[test]
fn txt_to_pdf_keeps_the_text_readable() {
    let out = convert(
        Format::Txt,
        Format::Pdf,
        "Déjà <b> & fin\r\nAutre ligne".as_bytes(),
    )
    .unwrap();
    assert!(out.starts_with(b"%PDF-"));
    let extracted = String::from_utf8(convert(Format::Pdf, Format::Json, &out).unwrap()).unwrap();
    assert!(extracted.contains("Déjà <b> & fin"), "{extracted}");
    assert!(extracted.contains("Autre ligne"), "{extracted}");
}
