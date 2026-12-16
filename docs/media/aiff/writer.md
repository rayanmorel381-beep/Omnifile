# AIFF — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/media/aiff/writer.rs) · [`rate.rs`](../../../src/media/aiff/rate.rs)

Writes a new AIFF with PCM layout and sound data, including the encoded sample rate and
chunk padding. The JSON path reconstructs from bounded interleaved integer samples; it
does not produce AIFF-C.

See also: [Data model](value.md) · [Parser](parser.md).

## Contract in practice

**Serialization:** write FORM/AIFF with a COMM declaration and a sound chunk, deriving
frame count from the PCM layout. Odd-length payloads receive IFF padding; padding is not
a sample. Use the shared JSON route for integer values, or `write_aiff(&Aiff)` to avoid
building an Omni tree.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn write_omni(value: &OmniValue) -> Result<Vec<u8>, OmniError>` | [writer.rs:5](../../../src/media/aiff/writer.rs#L5) |
| `pub fn write_aiff(audio: &Aiff<'_>) -> Result<Vec<u8>, ConvertError>` | [writer.rs:57](../../../src/media/aiff/writer.rs#L57) |
| `pub(super) fn decode(bytes: &[u8]) -> Result<u32, ConvertError>` | [rate.rs:4](../../../src/media/aiff/rate.rs#L4) |
| `pub(super) fn encode(rate: u32) -> [u8; 10]` | [rate.rs:17](../../../src/media/aiff/rate.rs#L17) |

## Write and read signed big-endian PCM

```rust
use omnifile::api::{parse_aiff, write_aiff, Aiff};

let audio = Aiff { channels: 1, sample_rate: 44100, bits_per_sample: 16, pcm: &[0xff, 0xfe, 0, 2] };
let bytes = write_aiff(&audio).unwrap();
assert_eq!(parse_aiff(&bytes).unwrap(), audio);
```
