# DOCX

The `docx` feature, included in `desktop`, reads and writes native WordprocessingML
packages. Use the shared `omnifile::api::parse_bytes` and `format_bytes` functions
with `Format::Docx`, or convert through the CLI:

```sh
omnifile input.docx docx json > document.json
omnifile document.json json docx > output.docx
```

The shared representation has a plain `text` view and a `blocks` array in document
order. It preserves main-story paragraphs, headings and simple tables, as well as
direct bold, italic and underline formatting, tabs and line breaks. Output is a
real OPC archive with a document part, content types, relationships and heading styles.

This is a content codec, not a layout-preserving Word editor. Images, hyperlinks
as links, headers, footers, footnotes, embedded objects, complete style inheritance
and merged-cell layout do not round-trip. No relationships are fetched or executed.

[ECMA-376](https://ecma-international.org/publications-and-standards/standards/ecma-376/)
defines the packaging and markup used by this codec.

## Implementation modules

- [Parser](parser.md)
- [Reader](reader.md)
- [Data model](value.md)
- [Writer](writer.md)

[Related tests](../../../src/desktop/docx/tests.rs).
