# WAV — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/media/wave/parser.rs)

Reads bounded RIFF chunks and validates the PCM format and payload alignment. Accepts
little-endian integer PCM at 8, 16, 24 or 32 bits; compressed WAVE and RF64 are outside
this parser.

See also: [Data model](value.md) · [Writer](writer.md).

## Contract in practice

**RIFF checks:** the outer byte count must agree with the input; `fmt ` and `data` are
unique; odd chunks are padded. The block alignment and byte rate must match the declared
channel count, sample size and rate. Skip ancillary chunks rather than interpreting them
as PCM.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn parse_wav(input: &[u8]) -> Result<Wave<'_>, ConvertError>` | [parser.rs:17](../../../src/media/wave/parser.rs#L17) |
