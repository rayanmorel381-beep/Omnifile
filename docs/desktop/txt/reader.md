# TXT — Reader

[Format guide](README.md) · [`reader.rs`](../../../src/desktop/txt/reader.rs)

The public `api::read_txt_lines` iterator accepts a buffered reader and preserves BOM,
line terminators and an unterminated last line. It reports invalid UTF-8 with a byte
offset; the streaming CLI can already have emitted prior valid lines.

See also: [Parser](parser.md) · [Writer](writer.md).

## Streaming example

```rust
use omnifile::api::read_txt_lines;
use std::io::Cursor;

let lines: Vec<_> = read_txt_lines(Cursor::new(b"a\r\nb")).map(Result::unwrap).collect();
assert_eq!(lines, ["a\r\n", "b"]);
```

For real files, pass a `BufReader<File>`. For conversions that return one
shared string, use the [parser](parser.md) instead.

## Contract in practice

**Failure contract:** offsets count bytes from the start of the input, including a BOM
if present. A read or UTF-8 error ends iteration. Use ordinary validation before writing
if a partial output is unacceptable; `--stream-txt` can already have emitted the
preceding valid lines when it encounters an error.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn read_txt_lines<R: BufRead>( mut source: R, ) -> impl Iterator<Item = Result<String, ConvertError>>` | [reader.rs:10](../../../src/desktop/txt/reader.rs#L10) |
| `pub(crate) fn validate_file(path: &Path) -> Result<(), ConvertError>` | [reader.rs:54](../../../src/desktop/txt/reader.rs#L54) |
