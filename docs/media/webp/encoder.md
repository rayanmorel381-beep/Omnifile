# WebP — Encoder

[Format guide](README.md) · [`encoder.rs`](../../../src/media/webp/encoder.rs) · [`coding.rs`](../../../src/media/webp/coding.rs) · [`container.rs`](../../../src/media/webp/container.rs)

Writes a deterministic static VP8L bitstream inside RIFF. The shared input is RGBA8;
this path does not choose a lossy quality setting or preserve source animation and
metadata.

See also: [Decoder](decoder.md) · [Prefix codes and distances](prefix.md).

## Contract in practice

**Result contract:** encodes the supplied RGBA8 pixels losslessly into static VP8L. Both
the pixel buffer size and container size must match the declared structure. Decoding the
generated file is suitable for checking exact RGBA equality, but file-byte equality with
another VP8L encoder is not expected.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn encode(image: &Raster) -> ExchangeResult<Vec<u8>>` | [encoder.rs:13](../../../src/media/webp/encoder.rs#L13) |
| `pub(super) fn write(writer: &mut Writer, frequencies: &[u32]) -> Self` | [coding.rs:10](../../../src/media/webp/coding.rs#L10) |
| `pub(super) fn emit(&self, writer: &mut Writer, symbol: usize)` | [coding.rs:65](../../../src/media/webp/coding.rs#L65) |
| `pub(super) fn simple(writer: &mut Writer, active: &[usize])` | [coding.rs:72](../../../src/media/webp/coding.rs#L72) |

## Verify a lossless RGBA round trip

```rust
use omnifile::api::{decode_image, encode_image, Format, Raster};

let image = Raster { width: 2, height: 1, rgba: vec![0, 0, 0, 0, 255, 64, 32, 255] };
let bytes = encode_image(Format::Webp, &image).unwrap();
assert_eq!(decode_image(Format::Webp, &bytes).unwrap().rgba, image.rgba);
```
