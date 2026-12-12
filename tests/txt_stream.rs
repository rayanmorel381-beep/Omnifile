#![cfg(feature = "txt")]

use omnifile::api::{Format, read_txt_lines, strict_validate_file, validate_file};
use std::io::{BufReader, Cursor, Write};
use std::process::{Command, Stdio};

#[test]
fn lines_preserve_every_byte_across_buffer_boundaries() {
    let source = "\u{feff}  Déjà\r\n\n→ fin";
    let lines = read_txt_lines(BufReader::with_capacity(1, Cursor::new(source)))
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(lines, ["\u{feff}  Déjà\r\n", "\n", "→ fin"]);
    assert_eq!(lines.concat(), source);
    assert_eq!(read_txt_lines(Cursor::new(b"")).count(), 0);
    assert_eq!(read_txt_lines(Cursor::new(b"a\n")).count(), 1);
}

#[test]
fn invalid_line_reports_absolute_offset_and_ends_the_stream() {
    let data = b"good\r\nvalid\xff\nignored";
    let mut lines = read_txt_lines(Cursor::new(data));
    assert_eq!(lines.next().unwrap().unwrap(), "good\r\n");
    let context = lines.next().unwrap().unwrap_err().context.unwrap();
    assert_eq!((context.offset, context.line, context.column), (11, 2, 6));
    assert!(lines.next().is_none());
    assert!(lines.next().is_none());

    let path = std::env::temp_dir().join(format!(
        "omnifile-invalid-stream-{}.txt",
        std::process::id()
    ));
    std::fs::write(&path, data).unwrap();
    for validate in [validate_file, strict_validate_file] {
        assert_eq!(
            validate(Format::Txt, &path).unwrap_err().context.unwrap(),
            context
        );
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn cli_streams_stdin_with_no_added_newline() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_omnifile"))
        .args(["--stream-txt", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let data = "  déjà\r\n→ sans retour";
    child
        .stdin
        .take()
        .unwrap()
        .write_all(data.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    assert_eq!(output.stdout, data.as_bytes());
}
