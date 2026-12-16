# JPEG — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/media/jpeg/writer.rs) · [`bit_writer.rs`](../../../src/media/jpeg/bit_writer.rs) · [`tables.rs`](../../../src/media/jpeg/tables.rs)

Writes baseline grayscale or three-component 4:4:4 JPEG using fixed quantization and
Huffman tables. Encoding discards alpha without treating it as a compositing operation
and does not copy source metadata.

See also: [Parser](parser.md).

## Contract in practice

**Raster contract:** the length of an RGBA8 buffer must match the dimensions. RGB values
become baseline JPEG samples; alpha is dropped, not blended onto white. This is a new
image and its pixels are not bit-identical to the input after lossy quantization. Use
PNG or lossless WebP when preserving alpha is required.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn encode(image: &Raster) -> ExchangeResult<Vec<u8>>` | [writer.rs:14](../../../src/media/jpeg/writer.rs#L14) |
| `pub fn bits(&mut self, value: u16, length: u8)` | [bit_writer.rs:16](../../../src/media/jpeg/bit_writer.rs#L16) |
| `pub fn amplitude(&mut self, value: i32, length: u8)` | [bit_writer.rs:31](../../../src/media/jpeg/bit_writer.rs#L31) |
| `pub fn finish(mut self) -> Vec<u8>` | [bit_writer.rs:40](../../../src/media/jpeg/bit_writer.rs#L40) |
