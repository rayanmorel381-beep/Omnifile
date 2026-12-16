# TXT — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/desktop/txt/parser.rs)

Validates UTF-8 bytes and places the complete text in a single shared string. The
plain-text path has no tokenizer, markup interpretation or newline conversion. Internal
styled blocks and spans are shared with the HTML/PDF paths; they are not a TXT grammar.

See also: [Reader](reader.md) · [Writer](writer.md).

## Contract in practice

**Input and output:** `api::parse_bytes(Format::Txt, b"a\r\nb")` returns the single
string `a\r\nb`, not an array of lines. Validation checks encoding without inferring
delimiters. If only incremental line access is needed, use the buffered reader instead
of materializing an OmniValue.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn parse(input: &[u8]) -> Result<OmniValue, ConvertError>` | [parser.rs:16](../../../src/desktop/txt/parser.rs#L16) |
| `pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError>` | [parser.rs:20](../../../src/desktop/txt/parser.rs#L20) |
| `pub(crate) fn describe(input: &[u8]) -> Result<Vec<String>, ConvertError>` | [parser.rs:24](../../../src/desktop/txt/parser.rs#L24) |
| `pub(super) fn disabled() -> ConvertError` | [parser.rs:29](../../../src/desktop/txt/parser.rs#L29) |
