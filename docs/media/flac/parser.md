# FLAC — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/media/flac/parser.rs) · [`value.rs`](../../../src/media/flac/value.rs)

Use `inspect_flac` to obtain STREAMINFO properties without decoding frames. The native
types separate stream metadata from the interleaved samples returned by the full
decoder.

See also: [Writer](writer.md).

## Contract in practice

**Inspect versus decode:** `inspect_flac` reports rate, channel count, sample size,
block-size bounds and optional samples per channel. A STREAMINFO count of zero means
unknown, not necessarily an empty stream. Inspecting metadata alone makes no claim that
all frames have valid checksums.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn bad(reason: &str) -> ConvertError` | [parser.rs:4](../../../src/media/flac/parser.rs#L4) |
| `pub fn inspect_flac(input: &[u8]) -> Result<FlacStreamInfo, ConvertError>` | [parser.rs:9](../../../src/media/flac/parser.rs#L9) |
| `pub(super) fn metadata(input: &[u8]) -> Result<(FlacStreamInfo, &[u8]), ConvertError>` | [parser.rs:13](../../../src/media/flac/parser.rs#L13) |
