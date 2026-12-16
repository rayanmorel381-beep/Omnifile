# MP3 — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/media/mp3/parser.rs) · [`value.rs`](../../../src/media/mp3/value.rs)

Scans the encoded stream by validated frame lengths, with optional ID3v2 and ID3v1
boundaries. Frame payloads are borrowed from input and not decoded; an optional CRC word
is not a verified PCM checksum.

See also: [Writer](writer.md).

## Contract in practice

**Boundaries:** detect an optional leading ID3v2 tag, then walk frames by their computed
sizes and check for a trailing ID3v1 tag. The input limit is 64 MiB and the frame cap is
100,000. Extra garbage is not resynchronized as if it were a valid audio track.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn read(input: &[u8]) -> ExchangeResult<Stream<'_>>` | [parser.rs:7](../../../src/media/mp3/parser.rs#L7) |
| `pub(super) fn id3v2_length(input: &[u8]) -> ExchangeResult<usize>` | [parser.rs:45](../../../src/media/mp3/parser.rs#L45) |
| `pub(super) fn is_id3v1(input: &[u8]) -> bool` | [parser.rs:82](../../../src/media/mp3/parser.rs#L82) |
