# DOCX — Reader

[Format guide](README.md) · [`reader/body.rs`](../../../src/desktop/docx/reader/body.rs) · [`reader/runs.rs`](../../../src/desktop/docx/reader/runs.rs) · [`xml.rs`](../../../src/desktop/docx/xml.rs)

Traverses the main story in document order and builds paragraphs, headings and tables.
Run collection carries direct bold, italic and underline alongside text, tabs and line
breaks. XML names are resolved in the context of WordprocessingML namespaces.

See also: [Parser](parser.md) · [Writer](writer.md).

## What downstream formats receive

The result contains ordered structured blocks and a separate plain-text view.
A target using only the text view cannot recover table boundaries or direct run
formatting. The [round-trip test](../../../src/desktop/docx/tests.rs) checks
paragraphs, headings, styled text and a table using the structured path.

## Contract in practice

**Output:** the ordered `blocks` array is the structural view; the top-level `text` is a
summary. Keep the blocks for a later DOCX rewrite. Within a paragraph, runs hold the
appearance associated with their text, while a tab or break becomes text rather than a
new paragraph. Content unsupported by the structural view cannot be recovered from its
summary.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(in crate::desktop::docx) fn read_body( word: &Word<'_>, body: &OmniValue, styles: &[(String, i64)], ) -> Result<OmniValue, ConvertError>` | [body.rs:9](../../../src/desktop/docx/reader/body.rs#L9) |
| `pub(super) fn alternate(node: &OmniValue) -> Option<&OmniValue>` | [body.rs:178](../../../src/desktop/docx/reader/body.rs#L178) |
| `pub(super) fn collect_runs( word: &Word<'_>, node: &OmniValue, style: InlineStyle, runs: &mut Vec<(InlineStyle, String)>, depth: usize, ) -> Result<(), ConvertError>` | [runs.rs:9](../../../src/desktop/docx/reader/runs.rs#L9) |
| `pub(super) fn attr<'a>(node: &'a OmniValue, name: &str) -> Option<&'a str>` | [xml.rs:13](../../../src/desktop/docx/xml.rs#L13) |
