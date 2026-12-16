# JPEG — Reader

[Format guide](README.md) · [`reader.rs`](../../../src/media/jpeg/reader.rs) · [`entropy.rs`](../../../src/media/jpeg/entropy.rs) · [`tables.rs`](../../../src/media/jpeg/tables.rs)

Decodes Huffman coefficients, handles restart markers, and uses the shared inverse DCT.
Reconstructs grayscale or three-component samples, with nearest-neighbor chroma
upsampling and opaque RGBA8 output.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**Raster path:** scan blocks read DC differences and AC coefficients, map zigzag
coefficients back to their block positions, dequantize and apply inverse DCT. Restart
boundaries reset predictors. The public route is `api::convert` or the raster API;
decoding emits opaque RGBA8 and does not rotate using EXIF.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn decode(input: &[u8]) -> ExchangeResult<Raster>` | [reader.rs:9](../../../src/media/jpeg/reader.rs#L9) |
| `pub fn read(&self, stream: &mut BitReader<'_>) -> ExchangeResult<u8>` | [entropy.rs:32](../../../src/media/jpeg/entropy.rs#L32) |
| `pub fn bits(&mut self, length: u8) -> ExchangeResult<u32>` | [entropy.rs:58](../../../src/media/jpeg/entropy.rs#L58) |
| `pub fn signed(&mut self, length: u8) -> ExchangeResult<i32>` | [entropy.rs:76](../../../src/media/jpeg/entropy.rs#L76) |
