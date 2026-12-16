# MP3 — Lexer

[Format guide](README.md) · [`lexer.rs`](../../../src/media/mp3/lexer.rs)

Interprets the MPEG version, Layer III bitrate and sample-rate fields to obtain an
encoded frame length. Free-format input cannot be split by this logic and is rejected.

See also: [Parser](parser.md).

## Contract in practice

**Header versus payload:** four header bytes establish MPEG version, bitrate, sample
rate and channel mode. Those fields determine frame extent; protection and channel mode
determine CRC/side-info lengths. The lexer does not turn scale factors or spectral
payload into samples.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn read(input: &[u8]) -> ExchangeResult<Self>` | [lexer.rs:27](../../../src/media/mp3/lexer.rs#L27) |
| `pub(super) fn reservoir_offset(self, payload: &[u8]) -> usize` | [lexer.rs:106](../../../src/media/mp3/lexer.rs#L106) |
