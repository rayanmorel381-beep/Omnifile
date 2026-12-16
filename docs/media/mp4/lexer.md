# MP4 — Lexer

[Format guide](README.md) · [`lexer.rs`](../../../src/media/mp4/lexer.rs)

Walks bounded atom extents and reads normal and extended-size box headers. The lexer
determines byte boundaries; structural interpretation and sample checks are separate.

See also: [Parser](parser.md).

## Contract in practice

**Box framing:** parse a four-byte size and a four-byte type, then honor extended sizes
where signaled. Bounds checks apply before slicing; box sizes do not prescribe how an
unknown leaf is interpreted. The parser additionally caps inputs at 64 MiB, nesting at
12 and counts at 100,000 boxes and 2,000,000 table entries.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn be32(data: &[u8], at: usize) -> Result<u32, ConvertError>` | [lexer.rs:4](../../../src/media/mp4/lexer.rs#L4) |
| `pub(super) fn four(data: &[u8], at: usize) -> Result<[u8; 4], ConvertError>` | [lexer.rs:8](../../../src/media/mp4/lexer.rs#L8) |
| `pub(super) fn be64(data: &[u8], at: usize) -> Result<u64, ConvertError>` | [lexer.rs:14](../../../src/media/mp4/lexer.rs#L14) |
| `pub(super) fn count(data: &[u8], at: usize, width: usize) -> Result<usize, ConvertError>` | [lexer.rs:22](../../../src/media/mp4/lexer.rs#L22) |
