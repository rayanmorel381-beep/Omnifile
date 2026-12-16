# FLAC — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/media/flac/writer.rs) · [`bits.rs`](../../../src/media/flac/bits.rs)

Writes lossless constant or verbatim subframes and frame checksums. This keeps samples
exact but does not choose optimized predictors or preserve metadata blocks from an input
stream. Use native write for PCM beyond the bounded JSON bridge.

See also: [Parser](parser.md).

## Contract in practice

**Trade-off:** constant channels compress efficiently; nonconstant channels use verbatim
samples. The result is lossless but may be larger than an encoder that searches LPC
predictors. Frame CRCs are emitted; the optional STREAMINFO PCM MD5 is not computed. Use
the native API for audio larger than the JSON bridge.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn write_flac(audio: &FlacAudio) -> Result<Vec<u8>, ConvertError>` | [writer.rs:15](../../../src/media/flac/writer.rs#L15) |
| `pub(crate) fn write_omni(value: &OmniValue) -> Result<Vec<u8>, ConvertError>` | [writer.rs:85](../../../src/media/flac/writer.rs#L85) |
| `pub(crate) fn text_error() -> ConvertError` | [writer.rs:126](../../../src/media/flac/writer.rs#L126) |
| `pub(crate) fn normalize(input: &[u8]) -> Result<Vec<u8>, ConvertError>` | [writer.rs:130](../../../src/media/flac/writer.rs#L130) |

## Contrast stream inspection with sample decoding

```rust
use omnifile::api::{decode_flac, inspect_flac, write_flac, FlacAudio};

let audio = FlacAudio { sample_rate: 8000, channels: 1, bits_per_sample: 16, samples: vec![0; 32] };
let bytes = write_flac(&audio).unwrap();
assert_eq!(inspect_flac(&bytes).unwrap().sample_rate, 8000);
assert_eq!(decode_flac(&bytes).unwrap().samples, audio.samples);
```
