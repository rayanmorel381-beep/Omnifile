# ODS — Data model

[Format guide](README.md) · [`value.rs`](../../../src/desktop/ods/value.rs)

Defines workbook limits and helpers for ordered `sheets` and `rows`. The limits include
256 sheets, 250,000 cells and 16 MiB of expanded text; repeat counts do not bypass them.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**Shape:** `sheets` contains objects with `name` and `rows`. Rows are positional arrays;
use JSON null for an interior empty cell. The limit of 1,048,576 rows and 16,384 columns
is separate from the 250,000 populated/expanded cell budget and the 128 KiB per-cell
text budget. Do not estimate memory from the compressed archive size.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn bad(message: impl std::fmt::Display) -> ConvertError` | [value.rs:12](../../../src/desktop/ods/value.rs#L12) |
| `pub(super) fn field_pair(name: &str, value: OmniValue) -> (String, OmniValue)` | [value.rs:24](../../../src/desktop/ods/value.rs#L24) |
| `pub(super) fn text_size(value: &OmniValue) -> usize` | [value.rs:32](../../../src/desktop/ods/value.rs#L32) |
| `pub(super) fn worksheet_name(s: &str) -> bool` | [value.rs:40](../../../src/desktop/ods/value.rs#L40) |
