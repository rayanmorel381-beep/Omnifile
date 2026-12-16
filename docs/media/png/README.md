# PNG

The `png` feature is included in `media`. It enables a native PNG codec
built on Omni's shared zlib/DEFLATE implementation, with no external runtime
or added Cargo dependency.

- `omnifile::media::png::decode_rgba` provides the width, height and row-major
  RGBA8 pixels. The decoder supports the five PNG color types, all their
  permitted bit depths, palette and color-key transparency, the five
  scanline filters, and Adam7 interlacing.
- `omnifile::media::png::encode_rgba` writes non-interlaced RGBA8 PNG with
  adaptive scanline filtering.
- `omnifile::media::png::read` and `write` validate and return the input
  PNG unchanged, preserving metadata and source sample depth.

Raster conversion keeps the high byte of 16-bit samples and decodes the
default image only; it does not apply color profiles or expand APNG frames.
An image is limited to 32,768 pixels per side, 16,777,216 pixels total, and
160 MiB of input bytes.

See the [PNG specification](https://www.w3.org/TR/png/) and
[Cargo features](../../FEATURES.md).

## Implementation modules

- [Lexer](lexer.md)
- [Parser](parser.md)
- [Scanline filters](filter.md)
- [Writer](writer.md)
- [Byte and pixel API](codec.md)

[Related tests](../../../tests/png_codec.rs).
