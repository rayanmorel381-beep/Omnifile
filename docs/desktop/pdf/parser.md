# PDF parser and text extraction

[Rust source](../../../src/desktop/pdf/parser/document.rs) · [Text reader](reader.md) · [Feature profiles](../../FEATURES.md)

This implementation is available only with explicit `pdf` activation, not through default or `full`. Use byte input and configurable parser limits. Validation and owned-tree conversion are separate operations where indicated.

The experimental PDF parser requires the pdf Cargo feature. It reads bytes,
not a UTF-8 string. Use [the PDF writer guide](writer.md) for export.

| Native API | What it checks or returns |
|---|---|
| PdfParser::new(bytes).limits(limits).parse() | Header version and active page count |
| parse_pdf(bytes) | Same inspection with default limits |
| validate_pdf(bytes) / strict_validate_pdf(bytes) | Active cross-reference chain and page tree; both use the same structural checks |
| validate_pdf_file(path) | Structural validation of the file bytes |
| core::parse_bytes(Format::Pdf, bytes) or conversion from PDF | Version, page count and text when extraction succeeds |

The default PdfLimits.max_objects is 100,000. The parser follows classic
cross-reference tables and cross-reference streams, including supported
incremental updates and compressed objects. It traverses the actual page
tree instead of counting occurrences of /Type /Page.

Text extraction reads supported page content streams and the active font
resources, including ToUnicode mappings where present. It does not reconstruct
layout or extract text inside Form XObjects. Encrypted documents are not
supported. A PDF may pass structural validation yet yield no text if its
pages contain only images. The reported version comes from the header.

## Optional OCR

~~~bash
OMNIFILE_NO_BROWSER=1 cargo run --features pdf -- --ocr eng scan.pdf pdf json
~~~

Install pdftoppm (Poppler), Tesseract and the desired language packs. Use
tesseract --list-langs to see available codes. OCR is used for pages on which
the parser extracted no text. It returns recognized text, not a searchable
copy of the original PDF. See [the local browser runtime](../../BROWSER_RUNTIME.md)
for browser OCR and [feature profiles](../../FEATURES.md) for activation.
