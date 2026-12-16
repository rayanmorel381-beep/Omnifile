# TIFF raster images

Cargo feature: tiff. See [feature profiles](../../FEATURES.md).

## Native reader and writer

Native classic TIFF decoding for single-page strip-based 8-bit grayscale/RGB/RGBA, both endian orders. Reads uncompressed, LZW, zlib/Deflate and PackBits strips, with optional horizontal differencing. Writes little-endian, uncompressed RGBA with straight alpha.

## Omni API and CLI

Use api::parse_bytes(Format::Tiff, bytes) for validation and an editable
Omni value, then api::format_bytes(Format::Tiff, &value) to emit a file.
The CLI can export to JSON and rebuild the supported profile from that JSON.

## Model and limits

Use decode_image/encode_image for raw RGBA; parse_bytes/format_bytes support the same raster JSON model as PNG. Cross-conversion to PNG, baseline JPEG or lossless WebP uses shared pixels. Input limit 128 MiB; raster limit 16,777,216 pixels. No BigTIFF, tiles, multiple pages, non-default orientation or ICC color transforms.

[Source module](../../../src/media/tiff/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
