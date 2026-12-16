# ODS — Reader

[Format guide](README.md) · [`reader.rs`](../../../src/desktop/ods/reader.rs) · [`cell.rs`](../../../src/desktop/ods/cell.rs)

Expands repeated rows and columns under a workbook budget and walks nested row groups.
Interprets cell types separately from their displayed paragraphs; trailing blank rows
used only for formatting need not appear in the model.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**Expansion:** repeated rows/cells consume the same limits as explicitly present
rows/cells. The reader distinguishes an interior blank before another value from
trailing empty formatting. Cell decoding combines the ODF value kind with the relevant
value attributes; a cached formula result is kept separate from the formula.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn workbook(spreadsheet: &Element) -> Result<OmniValue, ConvertError>` | [reader.rs:19](../../../src/desktop/ods/reader.rs#L19) |
| `pub(super) fn count(node: &Element, attr: &str, bound: usize) -> Result<usize, ConvertError>` | [reader.rs:50](../../../src/desktop/ods/reader.rs#L50) |
| `pub(super) fn read_cell(cell: &Element) -> Result<OmniValue, ConvertError>` | [cell.rs:8](../../../src/desktop/ods/cell.rs#L8) |
