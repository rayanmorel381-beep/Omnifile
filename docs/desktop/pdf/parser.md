# PDF parser and text extraction

[Rust source](../../../src/desktop/pdf/parser/document.rs) · [Text reader](reader.md) · [Feature profiles](../../FEATURES.md)

The native parser reads bytes rather than a UTF-8 string and supports configurable
structural limits. See [feature profiles](../../FEATURES.md) for builds and
[the PDF writer guide](writer.md) for export.

| Native API | What it checks or returns |
|---|---|
| PdfParser::new(bytes).limits(limits).parse() | Header version and active page count |
| parse_pdf(bytes) | Same inspection with default limits |
| validate_pdf(bytes) / strict_validate_pdf(bytes) | Active cross-reference chain and page tree; both use the same structural checks |
| validate_pdf_file(path) | Structural validation of the file bytes |
| api::parse_bytes(Format::Pdf, bytes) | Version, page count and native text; no OCR |

The default PdfLimits.max_objects is 100,000. The parser follows classic
cross-reference tables and cross-reference streams, including supported
incremental updates and compressed objects. It traverses the actual page
tree instead of counting occurrences of /Type /Page.

Text extraction reads supported page content streams and the active font
resources, including ToUnicode mappings where present. It does not reconstruct
layout or extract text inside Form XObjects. Encrypted documents are not
supported. A PDF may pass structural validation yet yield no text if its
pages contain only images. The reported version comes from the header.

## OCR on every page

~~~bash
OMNIFILE_NO_BROWSER=1 cargo run --features pdf -- --ocr eng scan.pdf pdf json
~~~

PDF-to-other-format conversion attempts OCR on every page, including pages
with embedded text, using English by default. The native text stays in
`text`; when both are available, the full recognized transcript is in
`ocr_text`. Scans without native text use `text` for their OCR result.

Install Poppler (`pdftoppm`), Tesseract and the desired language packs.
`tesseract --list-langs` lists the installed languages. The CLI's `--ocr` option
changes the language and reports failures as errors. Automatic conversion
reports an `ocr_error` alongside usable native text when OCR fails; without
either source of text, it returns an error. PDF validation, layout inspection
and PDF-to-PDF copies do not run OCR. The input file is not modified.
