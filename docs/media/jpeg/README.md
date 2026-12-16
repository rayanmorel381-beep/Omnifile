# JPEG

The `jpeg` feature, included in `media`, enables native pixel decoding and
encoding without an external library or executable. It uses baseline sequential
DCT with Huffman coding as specified in
[ITU-T T.81](https://www.itu.int/itu-t/recommendations/rec.aspx?id=2633&lang=en).

- **Decode:** 8-bit, single-scan grayscale and three-component YCbCr/RGB. Common
  chroma sampling ratios (4:4:4, 4:2:2, 4:2:0) and restart markers are handled.
  Chroma upsampling is nearest-neighbor and output alpha is opaque.
- **Encode:** 8-bit grayscale or YCbCr 4:4:4. Compression is lossy, uses a fixed
  quantization table, and discards alpha without changing the saved RGB samples
  based on their opacity.
- **Limits:** 4,194,304 pixels, 65,535 pixels per axis, and 32 MiB decode input.
  Progressive, arithmetic-coded, multi-scan, lossless, and four-channel JPEGs
  are unsupported. Metadata, including EXIF orientation and ICC profiles, is
  not applied or preserved.

See [feature profiles](../../FEATURES.md) for codec availability.

## Implementation modules

- [Parser](parser.md)
- [Reader](reader.md)
- [Writer](writer.md)

[Related tests](../../../src/media/jpeg/tests.rs).
