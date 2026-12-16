# MP3 — Omni exchange

[Format guide](README.md) · [`interchange.rs`](../../../src/media/mp3/interchange.rs)

Projects the encoded frames plus supported tags to a typed shared representation with
hex byte payloads. Treat it as a serialized stream, not a decoded waveform or a safe way
to reorder frames.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**JSON fields:** `representation`, `id3v2_hex`, `frames`, `id3v1_hex`. An authoritative
frame is `header_hex` (four bytes) plus `payload_hex` (exact encoded remainder). Fields
such as `sample_rate_hz`, `samples_per_frame` and `main_data_begin` describe the input
and are not substitutes for those bytes.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn parse_omni(input: &[u8]) -> Result<Value, ConvertError>` | [interchange.rs:10](../../../src/media/mp3/interchange.rs#L10) |
| `pub(crate) fn write_omni(value: &Value) -> Result<Vec<u8>, ConvertError>` | [interchange.rs:45](../../../src/media/mp3/interchange.rs#L45) |
