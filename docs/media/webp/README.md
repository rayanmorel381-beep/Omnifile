# WebP

The native codec reads and writes static lossless WebP (VP8L) in the RIFF
container. It reads predictors, subtract-green and color transforms, indexed
palettes, color-cache symbols and LZ77 pixel copies. The writer emits a
deterministic VP8L stream. It exchanges pixels via the shared RGBA8 raster model.
No FFmpeg or system codec is needed at runtime.

Lossy VP8, animation and arbitrary metadata preservation are not supported.
Reference: [WebP Lossless Bitstream Specification](https://developers.google.com/speed/webp/docs/webp_lossless_bitstream_specification).

## Implementation modules

- [Decoder](decoder.md)
- [Pixel transforms](transform.md)
- [Prefix codes and distances](prefix.md)
- [Encoder](encoder.md)

[Related tests](../../../tests/media_raster.rs).
