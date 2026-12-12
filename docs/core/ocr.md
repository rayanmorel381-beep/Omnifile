# Local OCR

[Omni's OCR module](../../src/core/omni/ocr/mod.rs) runs Tesseract on raster
images, using the requested installed language packs and bounded process I/O.
The [PDF rasterizer](../../src/desktop/pdf/reader/raster.rs) uses Poppler
(`pdftoppm`) to rasterize each page. The conversion policy lives in
[Omni's reader](../../src/core/omni/reader.rs), not in the PDF parser or writer.

PDF-to-other-format conversion attempts OCR on every page, including native
text pages. It keeps `text` and, if both sources produce text, `ocr_text`
separately. Plain structural validation, native `parse_bytes`, layout
inspection and PDF-to-PDF copies do not run subprocesses. Explicit OCR
requests report tool or language failures; automatic conversion can preserve
usable native text and report `ocr_error`. OCR is local and is not a searchable
PDF writer.

The OCR path limits PDF inputs to 128 MiB and 100 pages, raster output to
10 MiB per page, recognized text to 1 MiB per page and 16 MiB per document,
and applies per-process and per-document deadlines. A successful cross-build
does not imply the external OCR binaries or language packs exist on that target.

See [PDF usage and output fields](../desktop/pdf/parser.md#ocr-on-every-page).
