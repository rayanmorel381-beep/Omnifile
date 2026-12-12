# PDF reader

The [reader](../../../src/desktop/pdf/reader/extract.rs) extracts existing text
using the parsed page tree and the PDF's font encodings. It does not interpret
Markdown or select a destination format. Conversions, including optional OCR,
are dispatched by [omni](../../../src/core/omni/parser.rs) through
the public API.
