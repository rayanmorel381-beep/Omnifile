# FLAC — Decoder

[Format guide](README.md) · [`decode.rs`](../../../src/media/flac/decode.rs) · [`header.rs`](../../../src/media/flac/header.rs) · [`subframe.rs`](../../../src/media/flac/subframe.rs) · [`residual.rs`](../../../src/media/flac/residual.rs) · [`bits.rs`](../../../src/media/flac/bits.rs)

Validates frame headers, CRCs and the stream's declared sample count. Reconstructs
constant, verbatim, fixed-predictor and LPC subframes, including Rice residuals and
stereo decorrelation. No float PCM is introduced by this path.

## Contract in practice

**Frame path:** interpret blocking strategy and channel assignment, check frame header
integrity, decode subframes/residuals, restore signed samples, interleave channels and
check frame CRC. The native output budget is 16,777,216 interleaved samples; the JSON
exchange has a separate 96,000-sample budget.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn decode_flac(input: &[u8]) -> Result<FlacAudio, ConvertError>` | [decode.rs:13](../../../src/media/flac/decode.rs#L13) |
| `pub(crate) fn validate_omni(input: &[u8]) -> Result<(), ConvertError>` | [decode.rs:97](../../../src/media/flac/decode.rs#L97) |
| `pub(crate) fn parse_omni(input: &[u8]) -> Result<OmniValue, ConvertError>` | [decode.rs:101](../../../src/media/flac/decode.rs#L101) |
| `pub(crate) fn to_wave(input: &[u8]) -> Result<Vec<u8>, ConvertError>` | [decode.rs:131](../../../src/media/flac/decode.rs#L131) |
