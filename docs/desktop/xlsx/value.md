# XLSX — Data model

[Format guide](README.md) · [`value.rs`](../../../src/desktop/xlsx/value.rs)

Keeps shared workbook access and limits separate from the ZIP and XML traversal. Excel
coordinates are capped at 1,048,576 rows by 16,384 columns, with tighter independent
budgets for sheets and decoded cells.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**Limits:** 128 sheets, 250,000 cells, 16 MiB for one part and 64 MiB total expanded
data. Coordinate validation still applies even when most of a sheet is empty. The shared
workbook is a content model, with no Excel calculation engine attached.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn bad(reason: &str) -> ConvertError` | [value.rs:11](../../../src/desktop/xlsx/value.rs#L11) |
| `pub(super) fn local(name: &str) -> &str` | [value.rs:31](../../../src/desktop/xlsx/value.rs#L31) |
| `pub(super) fn tag(node: &Value) -> &str` | [value.rs:35](../../../src/desktop/xlsx/value.rs#L35) |
| `pub(super) fn children(node: &Value) -> impl Iterator<Item = &Value>` | [value.rs:39](../../../src/desktop/xlsx/value.rs#L39) |
