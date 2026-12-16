# PNG — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/media/png/parser.rs) · [`value.rs`](../../../src/media/png/value.rs)

Validates header color-type and depth combinations, then inflates image data through
shared zlib/DEFLATE. Unpacks samples over ordinary rows or Adam7 passes and applies
palette/key transparency to produce RGBA8. Decoding 16-bit samples to this raster keeps
the high byte.

See also: [Writer](writer.md).

## Contract in practice

**Decode order:** validate IHDR and palette/transparency structure → concatenate
consecutive IDAT bytes → inflate the expected scanline extent → reverse row filters →
unpack and place samples. Adam7 places each pass back into the full image. Indexed
colors require a palette and the decoder stops at the default image, not all APNG
frames.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn decode(input: &[u8]) -> ExchangeResult<Raster>` | [parser.rs:18](../../../src/media/png/parser.rs#L18) |
| `pub(super) fn parse(data: &[u8]) -> ExchangeResult<Self>` | [value.rs:17](../../../src/media/png/value.rs#L17) |
| `pub(super) fn channels(self) -> usize` | [value.rs:41](../../../src/media/png/value.rs#L41) |
| `pub(super) fn bits_per_pixel(self) -> usize` | [value.rs:50](../../../src/media/png/value.rs#L50) |
