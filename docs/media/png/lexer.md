# PNG — Lexer

[Format guide](README.md) · [`lexer.rs`](../../../src/media/png/lexer.rs)

Splits the PNG signature and chunk stream into bounded chunk records. The chunk cursor
checks framing and integrity before the decoder interprets image headers, palette and
data.

See also: [Parser](parser.md).

## Contract in practice

**Chunk record:** four length bytes, four alphabetic type bytes, the declared data
bytes, and a CRC over type plus data. Reject invalid names, truncated payloads and
checksum mismatches before handing a chunk to the parser. Ordering rules live in the
parser, not the chunk cursor.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn new(input: &'a [u8]) -> ExchangeResult<Self>` | [lexer.rs:14](../../../src/media/png/lexer.rs#L14) |
| `pub(super) fn is_empty(&self) -> bool` | [lexer.rs:21](../../../src/media/png/lexer.rs#L21) |
| `pub(super) fn next(&mut self) -> ExchangeResult<Chunk<'a>>` | [lexer.rs:25](../../../src/media/png/lexer.rs#L25) |
