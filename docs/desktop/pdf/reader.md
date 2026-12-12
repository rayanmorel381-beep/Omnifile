# PDF reader

The [reader](../../../src/desktop/pdf/reader/extract.rs) extracts existing text
using the parsed page tree and the PDF's font encodings. It does not interpret
Markdown or select a destination format. The parsed PDF document lives in
`parser/document.rs`; the reader keeps each page’s font and graphics state in
`reader/context.rs`. Omni coordinates all-page OCR during PDF text conversion.
The PDF reader rasterizes pages; the shared engine in `core/omni/ocr/` recognizes
the raster images. See [OCR on every page](parser.md#ocr-on-every-page).

For the coordinates returned by the public API, see [PDF layout](layout.md).
