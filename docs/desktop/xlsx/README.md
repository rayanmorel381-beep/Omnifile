# XLSX

The native SpreadsheetML reader and writer use the `xlsx` feature, included in
`desktop`. The reader handles multiple worksheets, sparse cells, shared/inline
strings, scalar values, and ordinary formulas with cached results. The writer
accepts the workbook model, a shared table, or rows of cells. It does not evaluate
formulas or preserve styles, images, charts, merged cells, or macros. Shared and
array formulas are rejected rather than expanded incorrectly.

Use `omnifile::api::convert` for JSON, ODS and single-sheet TSV/CSV export.
A workbook written to the same format as its input is validated and returned
unchanged. Cross-format conversion preserves only supported content.

Reference: [ECMA-376](https://ecma-international.org/publications-and-standards/standards/ecma-376/).

## Implementation modules

- [Parser](parser.md)
- [Reader](reader.md)
- [Data model](value.md)
- [Writer](writer.md)

[Related tests](../../../src/desktop/xlsx/tests.rs).
