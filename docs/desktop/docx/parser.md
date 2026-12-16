# DOCX — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/desktop/docx/parser.rs)

Resolves the main WordprocessingML part from package relationships and content types,
then loads the heading styles used by the body reader. Reads package parts through the
shared ZIP layer; no external relationship is opened.

See also: [Reader](reader.md) · [Data model](value.md) · [Writer](writer.md).

## Contract in practice

**Package path:** open ZIP → read `_rels/.rels` and `[Content_Types].xml` → select
exactly one internal office-document relationship → verify the main part's content type
→ parse the Word document and its styles → pass the body to the reader. A ZIP archive by
itself is insufficient. Missing, ambiguous or external main relationships fail rather
than falling back to a guessed filename.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn read(input: &[u8]) -> Result<OmniValue, ConvertError>` | [parser.rs:19](../../../src/desktop/docx/parser.rs#L19) |
