# XLSX — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/desktop/xlsx/parser.rs) · [`package.rs`](../../../src/desktop/xlsx/package.rs)

Opens the workbook package, resolves local relationships to the workbook and worksheets,
and reads optional shared strings. Reading is bounded per XML part and across the
expanded package.

See also: [Reader](reader.md) · [Data model](value.md) · [Writer](writer.md).

## Contract in practice

**Package path:** find the workbook from package relationships, then resolve sheet
relationships rather than treating sheet order as a guess from filenames.
`sharedStrings.xml` is optional and its absence does not prevent reading inline strings.
The parser does not fetch external relationships.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn read(input: &[u8]) -> Result<Value, ConvertError>` | [parser.rs:14](../../../src/desktop/xlsx/parser.rs#L14) |
| `pub fn open(input: &'a [u8]) -> Result<Self, ConvertError>` | [package.rs:20](../../../src/desktop/xlsx/package.rs#L20) |
| `pub fn xml(&mut self, path: &str) -> Result<Value, ConvertError>` | [package.rs:27](../../../src/desktop/xlsx/package.rs#L27) |
| `pub fn require_workbook_type(&mut self, part: &str) -> Result<(), ConvertError>` | [package.rs:35](../../../src/desktop/xlsx/package.rs#L35) |
