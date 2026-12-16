# XLSX — Reader

[Format guide](README.md) · [`reader.rs`](../../../src/desktop/xlsx/reader.rs) · [`cell.rs`](../../../src/desktop/xlsx/cell.rs) · [`text.rs`](../../../src/desktop/xlsx/text.rs)

Reconstructs sparse rows from cell references and distinguishes shared strings, inline
strings and typed scalars. Decodes SpreadsheetML UTF-16 escape sequences in strings;
ordinary formulas may carry cached values but shared and array formulas are not
expanded.

See also: [Parser](parser.md) · [Writer](writer.md).

## Sparse cells

A row with values in A and C needs a null between those values. Column
coordinates describe the position, not the order of matching XML children.
The [reader tests](../../../src/desktop/xlsx/tests.rs) verify sparse addresses
and shared strings.

## Contract in practice

**Cell interpretation:** a reference such as C2 supplies the column position, while the
type selects shared string, inline text, boolean, numeric or other supported content. A
shared-string index refers to a separate table; it is not shown as a literal number. A
normal formula keeps its text and may keep a cached scalar. Shared and array formulas
are rejected.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn shared_strings(xml: &Value) -> Result<Vec<String>, ConvertError>` | [reader.rs:11](../../../src/desktop/xlsx/reader.rs#L11) |
| `pub(super) fn rows( xml: &Value, strings: &[String], used: &mut usize, used_text: &mut usize, ) -> Result<Vec<Value>, ConvertError>` | [reader.rs:31](../../../src/desktop/xlsx/reader.rs#L31) |
| `pub(super) fn coordinate(reference: &str) -> Option<(usize, usize)>` | [cell.rs:7](../../../src/desktop/xlsx/cell.rs#L7) |
| `pub(super) fn read_cell( cell: &Value, strings: &[String], used_text: &usize, limit: usize, ) -> Result<Value, ConvertError>` | [cell.rs:23](../../../src/desktop/xlsx/cell.rs#L23) |
