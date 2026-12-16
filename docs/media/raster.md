# Raster image conversions

`omnifile::api::decode_image` and `encode_image` exchange a shared `Raster`:
width, height and tightly packed 8-bit RGBA pixels. Omni routes PNG, baseline
JPEG, static lossless WebP, and supported single-image TIFF files to their native codecs. It does not confuse pixels
with 3D geometry or share native format syntax between codecs.

For small images, the JSON representation is an object containing `width`,
`height` and an array of hexadecimal `rgba_hex` blocks. JSON pixel payloads are
limited to 2 MiB. Image-to-image conversion passes pixels directly instead.
Re-conversion to the same format validates and retains the original byte stream.

JPEG cannot retain alpha, and is lossy. PNG, lossless WebP and straight-alpha TIFF encode without
loss at RGBA8. Cross-format conversion preserves supported pixels, not arbitrary
metadata, color profiles or animation.
