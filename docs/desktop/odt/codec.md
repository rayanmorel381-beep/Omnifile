# OpenDocument Text (.odt)

Omnifile implements a native ODT reader and writer under the `odt` feature.
The [package](https://docs.oasis-open.org/office/OpenDocument/v1.3/OpenDocument-v1.3-part2-packages.html)
contains a manifest and a text document; the writer places the uncompressed
mimetype entry first. See the [OpenDocument 1.3 schema](https://docs.oasis-open.org/office/OpenDocument/v1.3/OpenDocument-v1.3-part3-schema.html).

The shared value contains an ordered `blocks` array and a plain `text`
summary. Paragraphs have `@type: "paragraph"` and `text`; headings add
`level`. Tables have `@type: "table"` and `rows`. Styled paragraphs can carry
`spans` with `text`, `bold`, `italic`, and `underline`. Explicit ODF spaces,
tabs and line breaks are read and written. Reads support text style inheritance,
repeated table cells and rows, and covered cells. List and section contents are
read as ordered text blocks without preserving list numbering or section layout.

Examples:

```sh
omnifile report.odt odt json
omnifile report.json json odt > rebuilt.odt
```

This is a structured-content codec, not a layout engine. It does not import
images, comments, embedded objects, encrypted content, page formatting, or
formula semantics. Only displayed text is kept from a table cell, and merged
cells are presented as their text followed by covered cells. The writer emits a
fresh package rather than preserving unsupported source parts. Package/XML
sizes, expanded text, blocks, and table dimensions are bounded.
