# PNG — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/media/png/writer.rs)

Encodes non-interlaced RGBA8 with adaptive row filters and writes PNG chunks with
checksums. Use this path to generate new pixels; it does not recreate metadata from a
decoded Raster.

See also: [Parser](parser.md).

## Contract in practice

**Output:** PNG signature, IHDR for non-interlaced 8-bit RGBA, compressed IDAT and IEND
with CRCs. The encoder chooses a row predictor before zlib/DEFLATE; re-encoding an input
with 16-bit samples or profiles will not recover them from an RGBA8 buffer. The
byte-copy API is the right path when those details must remain unchanged.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn encode(image: &Raster) -> ExchangeResult<Vec<u8>>` | [writer.rs:9](../../../src/media/png/writer.rs#L9) |
| `pub(super) fn encode_pixels( image_width: u32, image_height: u32, rgba: &[u8], ) -> ExchangeResult<Vec<u8>>` | [writer.rs:13](../../../src/media/png/writer.rs#L13) |
