# ODS — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/desktop/ods/parser.rs) · [`xml.rs`](../../../src/desktop/ods/xml.rs)

Opens the ZIP package, checks the spreadsheet media type and manifest, and finds the
spreadsheet body by XML namespace. Prefix spelling alone does not determine the meaning
of an element.

See also: [Reader](reader.md) · [Data model](value.md) · [Writer](writer.md).

## Contract in practice

**Package path:** read the ZIP metadata, then `content.xml`; resolve ODF namespace URIs,
locate the spreadsheet body and hand it to the workbook reader. The manifest is checked
rather than ignored. Encrypted package parts and unsupported XML/package contents do not
become empty worksheets.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn read(input: &[u8]) -> Result<OmniValue, ConvertError>` | [parser.rs:12](../../../src/desktop/ods/parser.rs#L12) |
| `pub(super) fn root(node: &'a OmniValue) -> Option<Self>` | [xml.rs:20](../../../src/desktop/ods/xml.rs#L20) |
| `pub(super) fn namespace(&self, prefix: &str) -> Option<&'a str>` | [xml.rs:41](../../../src/desktop/ods/xml.rs#L41) |
| `pub(super) fn is(&self, ns: &str, name: &str) -> bool` | [xml.rs:45](../../../src/desktop/ods/xml.rs#L45) |
