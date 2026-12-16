# ODS

Omnifile reads and writes OpenDocument spreadsheets natively with the `ods`
feature. Binary output goes through `omnifile::api::convert` or
`omnifile::api::format_bytes`. The output is an ODF 1.3 ZIP package; neither
reading nor writing launches an office application or resolves network links.

## Workbook model

The shared value contains a `sheets` array. Each sheet has a `name` and `rows`
(an array of cell arrays). Empty positions before a value use nulls.
Writers also accept an OmniValue table (headers become the first row) or a
plain array of rows (in one sheet).

Cells support booleans, integers, finite floats, exact UTF-8 text, empty cells,
and tagged values for dates, durations, currencies and percentages. A formula
uses `{formula, value?}` with an optional cached result. Simple A1 references,
ranges and argument separators translate between the shared formula spelling
and OpenFormula; native spelling is retained as `odf_formula` when needed.
Formulas are never evaluated by Omnifile. A complex native formula is not a
guarantee that another spreadsheet format can translate it.

The reader handles alternate XML namespace prefixes, repeated rows and
columns, and nested row groups. Trailing empty rows used only for formatting
are omitted. It accepts stored and Deflate-compressed ZIP entries and checks
the manifest and media type. Encryption and unsupported value types are
rejected. Styles, merged-cell geometry, embedded objects, charts and macros
are not round-tripped. Inputs and decompressed content are bounded, as are
expanded rows, cells and text.

Package and XML references: [OASIS ODF 1.3 Packages](https://docs.oasis-open.org/office/OpenDocument/v1.3/OpenDocument-v1.3-part2-packages.html)
and [OASIS ODF 1.3 Schema](https://docs.oasis-open.org/office/OpenDocument/v1.3/OpenDocument-v1.3-part3-schema.html).

## Implementation modules

- [Parser](parser.md)
- [Reader](reader.md)
- [Formula conversion](formula.md)
- [Data model](value.md)
- [Writer](writer.md)

[Related tests](../../../src/desktop/ods/tests.rs).
