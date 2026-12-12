# PDF layout

The [layout module](../../../src/desktop/pdf/layout/mod.rs) is private to the
crate. It holds point, rectangle and affine-matrix types shared by the reader
and writer, plus the rules that compose new pages.

## Inspect an existing PDF

Use `omnifile::api::read_pdf_layout(bytes)`. The result contains `pages`,
each with a `media_box`, `text_runs` and direct `images`. A text run has
its decoded text and a baseline origin; that origin is null when a reliable
glyph advance is not available. Images have their resource name, affine
matrix and axis-aligned bounds. Coordinates are in native PDF page space,
before page rotation. This API does not launch OCR, infer an editable layout,
or inspect nested form XObjects or inline images.

## Compose a new PDF

The composer positions text, images and rectangles. Font choice and widths,
line wrapping, tables and pagination all belong to `layout/`. The writer
does not calculate the layout again: `writer/content.rs` emits PDF drawing
commands, and `writer/serialize.rs` writes the page tree, resources, streams
and cross-references. The writer emits the symbol font objects; it does not
choose glyphs for layout.

[PDF parser](parser.md) · [PDF writer](writer.md) · [OCR](../../core/ocr.md)
