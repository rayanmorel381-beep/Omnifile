# TXT (plain text)

The `txt` feature is part of `desktop`. The native library and CLI recognize
`.txt` as plain UTF-8. Input is validated as UTF-8 and stored as one string,
without removing spaces or changing line endings. There is no lexer because
plain text does not define tokens.

~~~sh
OMNIFILE_NO_BROWSER=1 cargo run -- input.txt txt json
OMNIFILE_NO_BROWSER=1 cargo run -- input.md markdown txt > output.txt
~~~

In Rust, pass `Format::Txt` to the [format-neutral API](../../core/api.md).
Converting TXT to TXT preserves the original valid UTF-8 bytes. Markdown
exports its text content; tabular data exports as delimited text.
When converting TXT to HTML, the original text is escaped and displayed in a
preformatted block. TXT to TOML places the entire text in a single string
under the `text` key, rather than trying to interpret the contents as TOML.
TXT to PDF uses the plain-text PDF writer and its font coverage and wrapping.


## Streaming

Use `omnifile --stream-txt input.txt`, or `omnifile --stream-txt -` for standard
input. Both stream validated UTF-8 to standard output without changing bytes.
On malformed input the command fails; lines already written are not recalled.

In Rust, `api::read_txt_lines` accepts a `BufRead` source. The iterator keeps
LF and CRLF terminators, the BOM if present, and an unterminated final line.
Memory usage depends on the longest line. `validate_file` and
`strict_validate_file` also stream TXT; conversions that return an entire
`OmniValue` still materialize the text.

Implementation: [reader](../../../src/desktop/txt/reader.rs),
[parser](../../../src/desktop/txt/parser.rs) and [writer](../../../src/desktop/txt/writer.rs).

## Implementation modules

- [Parser](parser.md)
- [Reader](reader.md)
- [Writer](writer.md)

[Related tests](../../../tests/txt_stream.rs).
