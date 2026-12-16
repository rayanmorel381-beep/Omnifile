# DOCX — Writer

[Format guide](README.md) · [`writer/document.rs`](../../../src/desktop/docx/writer/document.rs) · [`writer/text.rs`](../../../src/desktop/docx/writer/text.rs) · [`writer/package.rs`](../../../src/desktop/docx/writer/package.rs)

Renders the shared blocks as WordprocessingML paragraphs and tables, then builds an OPC
archive with a document part, relationships, content types and styles. It reconstructs
supported content rather than patching the source package.

See also: [Data model](value.md) · [Parser](parser.md).

## Contract in practice

**From JSON:** keep paragraph, heading and table blocks in order and supply the `text`
of each paragraph or heading. Use the shared `format_bytes(Format::Docx, &value)` to
build a new package. To copy an existing document without dropping unsupported parts use
`convert(Docx, Docx, ...)`; formatting a decoded model reconstructs a new package.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn write(value: &OmniValue) -> Result<Vec<u8>, ConvertError>` | [document.rs:13](../../../src/desktop/docx/writer/document.rs#L13) |
| `pub(super) fn paragraph( out: &mut String, plain: &str, level: Option<i64>, spans: Option<&[OmniValue]>, ) -> Result<(), ConvertError>` | [text.rs:9](../../../src/desktop/docx/writer/text.rs#L9) |
| `pub(super) fn table( out: &mut String, rows: &[&[OmniValue]], budget: &mut Budget, ) -> Result<(), ConvertError>` | [text.rs:51](../../../src/desktop/docx/writer/text.rs#L51) |
| `pub(super) fn build(body: String) -> Result<Vec<u8>, ConvertError>` | [package.rs:27](../../../src/desktop/docx/writer/package.rs#L27) |

## Build a document from a shared value

```rust
use omnifile::api::{convert, Format};

let model = br#"{"blocks":[{"@type":"heading","level":1,"text":"Report"},
                         {"@type":"paragraph","text":"First paragraph."}]}"#;
let docx = convert(Format::Json, Format::Docx, model).unwrap();
assert!(docx.starts_with(b"PK"));
let text = convert(Format::Docx, Format::Txt, &docx).unwrap();
assert!(String::from_utf8(text).unwrap().contains("First paragraph."));
```
