# WAV — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/media/wave/writer.rs)

Builds RIFF/WAVE from a validated PCM layout and emits a new format/data chunk sequence.
PCM bytes are preserved without resampling; unrelated chunks are not recreated.

See also: [Data model](value.md) · [Parser](parser.md).

## Contract in practice

**Output:** derive byte rate and block alignment from the model; emit integer PCM format
tag 1 and the exact data bytes; count padding in RIFF rather than the PCM byte count. A
large native `Wave` need not first be serialized as JSON.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn write_wav(wave: &Wave<'_>) -> Result<Vec<u8>, ConvertError>` | [writer.rs:5](../../../src/media/wave/writer.rs#L5) |

## Write two unsigned 8-bit PCM samples

```rust
use omnifile::api::{parse_wav, write_wav, Wave};

let wave = Wave { channels: 1, sample_rate: 8000, bits_per_sample: 8, pcm: &[0, 128] };
let bytes = write_wav(&wave).unwrap();
assert_eq!(parse_wav(&bytes).unwrap().pcm, &[0, 128]);
```
