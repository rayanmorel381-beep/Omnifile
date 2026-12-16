# TXT — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/desktop/txt/writer.rs)

Writes the shared value through the plain-text output path. Strings are returned
literally; tables use the CSV writer and other values use the shared compact text
renderer. This layer does not render HTML or PDF. An unchanged valid TXT input can
round-trip byte for byte.

See also: [Parser](parser.md).

## Contract in practice

**Destination choice:** formatting a string as TXT writes that string as UTF-8; a table
uses CSV output with escaping appropriate to CSV cells. Plain text going to HTML or TOML
is routed by Omni to the destination writer; TXT does not add HTML tags, code fences or
TOML quotes itself.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn write(value: &OmniValue) -> Result<String, ConvertError>` | [writer.rs:8](../../../src/desktop/txt/writer.rs#L8) |
