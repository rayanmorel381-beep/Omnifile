# Format support matrix

See the [feature profiles](FEATURES.md) for what Cargo compiles. The [registry](../src/core/omni/format.rs)
recognizes names and aliases; [`codec.rs`](../src/core/omni/codec.rs) and the
[conversion dispatcher](../src/core/omni/parser.rs) determine which operations
actually work. Recognition, a native module, and a shared codec are different things.

| Family | Format | Shared API and CLI | Scope |
|---|---|---|---|
| Desktop | CSV, TSV | Read/write | UTF-8 tables |
| Desktop | TXT | Read/write | UTF-8; incremental line reader for large inputs |
| Desktop | HTML, Markdown, XML | Read/write | Native document models; not a full browser or layout engine |
| Desktop | INI, JSON, TOML, YAML | Read/write | Structured data, with format-specific validation |
| Desktop | PDML | Read/write | Packet-detail markup through its own format module |
| Desktop | PDF | Read/write | Structural inspection, native text/layout observations, local OCR on conversion, native PDF output |
| Desktop | DOCX, ODT | Read/write | Main document content: text, headings and tables |
| Desktop | XLSX, ODS | Read/write | Workbooks and supported cell values and formulas, without formula evaluation |
| Desktop | ZIP | Native API only | Stored/DEFLATE members; no `Format::Zip` |
| CAD | STEP, IGES | Read to geometry/JSON | Points and straight edges; native source byte preservation |
| CAD | DXF | Read to geometry/JSON; vertex CSV/TSV | ASCII lines; line writer is crate-internal |
| CAD | BREP, Parasolid | Not connected | Native opaque byte pass-through only |
| Mesh | OBJ | Read to geometry/JSON; vertex CSV/TSV | Native parser/writer for supported faces and attributes |
| Mesh | GLB, PLY | Read to geometry/JSON | Narrow GLB primitive and ASCII PLY subsets; native pass-through |
| Mesh | STL | Read/write, JSON exchange; vertex CSV/TSV | ASCII/binary triangles with format-specific precision limits |
| Mesh | FBX, glTF, 3MF | Not connected | Limited native header/package checks and byte pass-through |
| Media | PNG, JPEG, WebP | Read/write and raster conversion | PNG, baseline JPEG, static lossless VP8L; shared RGBA8 |
| Media | WAV, AIFF, FLAC | Read/write | Integer PCM or lossless audio; native WAV ↔ AIFF and WAV ↔ FLAC paths |
| Media | AAC/ADTS, MP3, Ogg, Opus | Read/write supported frame and page profiles | Retains encoded payloads; no PCM transcoding |
| Media | MP4, M4A, MOV, MKV, WebM | Read/write supported timeline and container profiles | Retains encoded payloads; no signal/video transcoding |
| Media | TIFF | Read/write supported single-page 8-bit raster profiles | Decodes raw/LZW/Deflate/PackBits strips, writes RGBA |
| Media | SVG | Validate XML root, read/write source text | No rendering or sanitization |
| MAO | Ableton Live, FL Studio and other project formats | Not connected | [Future work and scaffolding](mao/README.md); no usable DAW project codec |

Read/write describes the implemented model, not every input subtype or every
cross-format pair. For example, a vertex CSV does not retain faces, and an
Office text export does not retain page layout. See the [format guides](README.md)
before choosing a destination.
