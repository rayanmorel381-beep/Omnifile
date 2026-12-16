# DOCX — Data model

[Format guide](README.md) · [`value.rs`](../../../src/desktop/docx/value.rs)

Builds annotated inline text for the shared document blocks. The reader limits
individual XML parts to 16 MiB and bounds the block count, table cells, column count and
nesting depth.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**Independent limits:** 16 MiB per XML part; 32,000 blocks; 100,000 table cells; 63
columns; nesting depth 32. A structurally valid but larger package can fail. The
internal `InlineStyle` flags describe direct run formatting only; they are not a
complete style cascade or a page layout model.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn invalid(message: &str) -> ConvertError` | [value.rs:9](../../../src/desktop/docx/value.rs#L9) |
| `pub fn annotate(self, text: String) -> OmniValue` | [value.rs:21](../../../src/desktop/docx/value.rs#L21) |
| `pub fn block(&mut self, depth: usize) -> Result<(), ConvertError>` | [value.rs:52](../../../src/desktop/docx/value.rs#L52) |
| `pub fn cell(&mut self) -> Result<(), ConvertError>` | [value.rs:60](../../../src/desktop/docx/value.rs#L60) |
