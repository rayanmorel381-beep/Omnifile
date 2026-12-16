# AIFF — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/media/aiff/parser.rs) · [`rate.rs`](../../../src/media/aiff/rate.rs)

Reads FORM/AIFF, obtains PCM layout from COMM and uses the SSND offset and IFF chunk
padding. The shared WAV bridge swaps multi-byte samples and adjusts the signed 8-bit
representation without resampling.

See also: [Data model](value.md) · [Writer](writer.md).

## Contract in practice

**Checks:** FORM size must match the input; duplicate COMM or SSND chunks fail. COMM
declares frame count, sample size and extended sample rate. The SSND byte offset is
relative to the data following its offset/block-size fields. A mismatch between
available PCM and the declared frame count is rejected.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn parse_aiff(input: &[u8]) -> Result<Aiff<'_>, ConvertError>` | [parser.rs:13](../../../src/media/aiff/parser.rs#L13) |
| `pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError>` | [parser.rs:71](../../../src/media/aiff/parser.rs#L71) |
| `pub(crate) fn describe(input: &[u8]) -> Result<Vec<String>, ConvertError>` | [parser.rs:75](../../../src/media/aiff/parser.rs#L75) |
| `pub(crate) fn normalize(input: &[u8]) -> Result<Vec<u8>, ConvertError>` | [parser.rs:84](../../../src/media/aiff/parser.rs#L84) |
