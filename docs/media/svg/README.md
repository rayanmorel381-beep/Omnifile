# SVG

Cargo feature: svg. See [feature profiles](../../FEATURES.md).

## Native reader and writer

Parses UTF-8 XML, requires a single SVG root and checks explicit or prefixed SVG namespaces. DTDs and external entity resolution are not supported. The shared value is the exact source string; the writer validates and emits it unchanged.

## Omni API and CLI

Use api::parse_bytes(Format::Svg, bytes) for validation and an editable
Omni value, then api::format_bytes(Format::Svg, &value) to emit a file.
The CLI can export to JSON and rebuild the supported profile from that JSON.

## Model and limits

Structural SVG identification, not a feature-complete SVG validator, sanitizer or renderer. Scripts/URLs in the input are not executed or fetched. Do not treat a successful parse as proof the source is safe to embed.

[Source module](../../../src/media/svg/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
