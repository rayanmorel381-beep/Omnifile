# WebP — Decoder

[Format guide](README.md) · [`decoder.rs`](../../../src/media/webp/decoder.rs) · [`container.rs`](../../../src/media/webp/container.rs) · [`bits.rs`](../../../src/media/webp/bits.rs)

Extracts the VP8L payload from RIFF and decodes a bounded static image into RGBA8. Lossy
VP8 and animated WebP are outside this path. Handles color cache and backward pixel
copies in addition to literal pixels.

See also: [Pixel transforms](transform.md) · [Prefix codes and distances](prefix.md) · [Encoder](encoder.md).

## Contract in practice

**Pipeline:** unwrap RIFF/VP8L → read 14-bit dimensions and the lossless version →
decode transformed coded pixels → apply inverse transforms in reverse order → reorder
ARGB words into RGBA bytes. The pixel budget is 16,777,216 before allocating the full
raster.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn decode(input: &[u8]) -> ExchangeResult<Raster>` | [decoder.rs:10](../../../src/media/webp/decoder.rs#L10) |
| `pub(super) fn image( reader: &mut Reader<'_>, width: usize, height: usize, spatial: bool, ) -> ExchangeResult<Vec<u32>>` | [decoder.rs:39](../../../src/media/webp/decoder.rs#L39) |
| `pub(super) fn pixel_count(width: usize, height: usize) -> ExchangeResult<usize>` | [container.rs:5](../../../src/media/webp/container.rs#L5) |
| `pub(super) fn payload(input: &[u8]) -> ExchangeResult<&[u8]>` | [container.rs:18](../../../src/media/webp/container.rs#L18) |
