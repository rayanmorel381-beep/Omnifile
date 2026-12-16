# MP3 — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/media/mp3/writer.rs) · [`codec.rs`](../../../src/media/mp3/codec.rs)

Combines the encoded payloads and supported tags after validation. The native byte API
preserves encoded frame data; this is not an MP3 encoder and frames may depend on
earlier frames.

See also: [Parser](parser.md) · [Omni exchange](interchange.md).

## Contract in practice

**Authority:** native read/write validates then serializes the encoded stream; the JSON
bridge derives each frame size from the real header bytes. Changing a displayed bitrate
or channel label cannot re-encode a frame. Keep original packet order to preserve
bit-reservoir dependencies.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn write(document: &Stream<'_>) -> ExchangeResult<Vec<u8>>` | [writer.rs:4](../../../src/media/mp3/writer.rs#L4) |
| `pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>>` | [codec.rs:6](../../../src/media/mp3/codec.rs#L6) |
