# SVG

Cargo feature: svg. See [feature profiles](../../FEATURES.md).

## What the code does

Reads UTF-8 containing an opening `<svg` marker and preserves the source text. The shared byte codec exposes it as an OmniValue string and can write it back.

## How to use it

Use `api::parse_bytes(Format::Svg, bytes)`, `api::format_bytes(Format::Svg, &value)`.

## Limits

The marker check is not XML validation or sanitization. No vector rendering, pixel conversion, or external resource resolution is implemented.

[Source module](../../../src/media/svg/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
