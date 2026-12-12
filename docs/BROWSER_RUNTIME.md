# Browser preview and local Rust runtime

Omnifile has a Rust library and CLI, plus an optional local browser interface.
JavaScript is not required for parsing, validation or conversion through Rust or the CLI.

## Why JavaScript lives in template/

| File | Role |
|---|---|
| [template.html](../template/template.html) | HTML/CSS interface, drag-and-drop, previews and simplified browser-only utilities |
| [pdf_bridge.js](../template/pdf_bridge.js) | Handles browser File and Blob objects, sends PDF jobs to the local Rust runtime and downloads response bytes |
| [pdf_images.js](../template/pdf_images.js) | Resolves selected image files or optionally linked HTTPS images, prepares bounded JPEG payloads and reports missing images |
| [build.rs](../build.rs) | Inlines both scripts into the generated Omnifile.html; there is no separate JavaScript installation step |
| [src/runtime](../src/runtime) | Loopback HTTP request handling and native PDF conversion |

Opening Omnifile.html directly gives access to limited browser-only
conversions. Those JavaScript converters are not the Rust library. PDF is
unavailable there: a static page does not start the native runtime.

## Export Markdown to PDF with images

~~~bash
cargo run --features pdf -- --serve
~~~

Open the printed loopback address, select the Markdown file, and pick **PDF
(Rust)** as the output format. For document-relative images, select the image
files explicitly. The picker matches a unique selected filename; it does not
scan neighboring files. For public linked images, opt into **Load linked
HTTPS images**. A blocked or missing image is labeled rather than silently
omitted. Available images are written as JPEG streams. Restart the local server
after changing the build or the template.

The Rust runtime renders headings, styled text, lists, tables, code,
pagination and embedded images. It does not retrieve image URLs. Browser
fetches omit cookies and referrers and depend on the remote site's CORS
policy. The PDF route accepts same-origin requests over loopback and limits
the complete upload, including image data, to 16 MiB.

## Import PDF or run OCR

Use **PDF (Rust)** as the input and select a text or structured output format.
Import attempts OCR on every page, using English by default, and also preserves
the embedded text. It does not reproduce the original layout. To choose another
language, enter installed [OCR language codes](desktop/pdf/parser.md#ocr-on-every-page).
OCR is not used for PDF export or PDF-to-PDF copies. See [PDF writing](desktop/pdf/writer.md)
and [Cargo feature profiles](FEATURES.md).
