# PDF writer

[Rust source](../../../src/desktop/pdf/writer/text.rs) · [Feature profiles](../../FEATURES.md)

The `pdf` feature is included in `desktop` and `full`.

This is a native writer helper. Use the core facade when converting across formats, and check the target format’s fidelity limits.

PDF export is experimental. Enable pdf explicitly; neither default nor full
enables it. See [the browser runtime](../../BROWSER_RUNTIME.md) and
[feature profiles](../../FEATURES.md).

## Markdown documents

omnifile::api::convert(Format::Markdown, Format::Pdf, input) works from the parsed
Markdown document rather than a flattened OmniValue. It lays out headings,
bold and italic spans, lists, quotes, code, tables, and page breaks.
Code remains monospaced. Links are visibly styled; this is not a full
GitHub Markdown renderer or a browser print engine.

The native image-aware entry point is omnifile::api::convert_with_pdf_images.
It accepts the source and target formats, the document bytes, and PdfImageAsset
records that pair the exact image source with RGB JPEG bytes. The function
conversion_image_references lists the
sources recognized by the parser. The library does not retrieve the
references. The browser can supply selected local images or fetch and
convert linked HTTPS images after opt-in. The CLI does not retrieve linked
images. Missing images have an explicit placeholder.

~~~bash
cargo run --features pdf -- --serve
OMNIFILE_NO_BROWSER=1 cargo run --features pdf -- ReadMe.md markdown pdf > Omnifile.pdf
~~~

## Plain text and other input formats

The low-level write_pdf(text) helper creates an ASCII-compatible PDF 1.4
with paginated Courier text. Its direct API may replace a character
unsupported by WinAnsi with a question mark. The stricter conversion path
does not silently replace unrepresentable characters. It handles common
arrows, check marks and tree line drawing with built-in vector glyphs and
Unicode text mappings. The Markdown composer uses styled Latin fonts,
Courier for code, and the same vector glyphs.

PDF literals escape parentheses and backslashes; non-ASCII WinAnsi bytes
are written without breaking the cross-reference byte offsets. The generated
file uses a page tree, resource dictionaries, content streams, an xref table
and trailer. Image streams are embedded; the source pathname or URL is not
required to open the result.

The text blocks and spans exchanged between formats are defined in
`src/desktop/txt/parser.rs`. Wrapping, table widths, image sizing and page
breaks are handled in `src/desktop/pdf/layout/`. The writer packages the
positioned text, rectangles and images into PDF streams and objects.

## Shared layout

`src/desktop/pdf/layout/` defines page rectangles, user-space coordinates,
image transforms and the layout items returned by `api::read_pdf_layout`.
The parser follows inherited page boxes; the reader interprets content
positioning without reflowing it. Composition uses the same coordinate
types for new content. `writer/serialize.rs` serializes the composed pages
without recomputing their layout. Font metrics and symbol selection live in
`layout/font.rs`; PDF font objects and glyph outlines are emitted by the writer.
The shared layout model contains no OmniValue conversion.

The layout reader reports text origins where a supported positioning
operator establishes them, using `null` when a glyph advance would have to
be guessed. It reports direct image XObjects; it does not trace nested forms,
inline images or page rotation. Plain text extraction and the lossless
PDF-to-PDF copy retain their existing behavior.

See also [PDF layout](layout.md) for the read/write boundary.
