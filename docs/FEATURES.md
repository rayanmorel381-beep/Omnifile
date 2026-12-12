# Cargo feature profiles and format coverage

The [Cargo manifest](../Cargo.toml) is authoritative. A feature exposing a
module does not imply that every format variant has a working codec.
See the [documentation index](README.md) for individual file formats.

| Profile or flag | Contents |
|---|---|
| Default | The desktop profile |
| desktop | Text and office formats, including TXT and TSV |
| full | Desktop formats plus the CAD, mesh and media feature groups |
| pdf | Experimental native PDF inspection, text extraction and export |
| cad | STEP, IGES, BREP, Parasolid and DXF |
| mesh | GLB, FBX, PLY, OBJ, glTF, STL and 3MF |
| media | Images, audio and video, including WAV, AIFF and FLAC |
| MAO | Source scaffolding only; no Cargo feature or shared codec |

The shared Format registry is defined in `src/core/omni/format.rs`. Recognition
is not a substitute for codec support; unfinished codecs are tracked in the
[format support matrix](FORMAT_SUPPORT.md) and [roadmap](../ComingSoon.md).

- TSV has a UTF-8 table reader and writer.
- DOCX and ODT read and write structured text, headings and tables.
- XLSX and ODS read and write multi-sheet workbooks with typed cells. See the
  individual codec pages for formula support and format-specific limits.
- ZIP reads stored and DEFLATE-compressed package members with CRC checks and
  writes stored or DEFLATE-compressed members. Office codecs reuse the native ZIP and XML modules.
- WAV reads and writes integer PCM; STL reads and writes ASCII and binary.
- FLAC reads and writes native lossless audio; AIFF reads and writes integer PCM.
- PNG, baseline JPEG and static lossless WebP read and write real pixels through
  the [shared raster API](media/raster.md).
- MP3 exchanges validated Layer III frames; unfragmented MP4 and a bounded MKV
  subset exchange container structures and compressed packets. These paths do
  not decode MP3 to PCM, encode PCM to MP3, or transcode video.
- Formats still under implementation return an explicit unsupported-format error.

## Shared compression

Enabled formats call algorithms in `src/core/omni/compression/`; this
directory has no separate Cargo feature or dependence on a single format.
ZIP and PNG read/write DEFLATE, PDF reads DEFLATE and PackBits-style runs,
and Office and 3MF packages use DEFLATE through ZIP. PDF and PNG share the
byte predictors. JPEG calls the shared DCT and canonical prefix decoder;
lossless WebP uses the same prefix decoder and the shared LZ copy routine.
FLAC uses the Rice decoder for predictive residuals and the run detector
for constant subframes. There is no compression step for PCM or for formats
that only pass through encoded tracks or opaque containers.

Use the default feature group for normal library or CLI builds. PDF support
is enabled by desktop. PDF text conversion attempts OCR on every page.

~~~bash
cargo test --locked
cargo test --locked --no-default-features --features desktop
cargo test --locked --features full
cargo test --locked --features desktop --test pdf_ocr
~~~

TXT supports native UTF-8 input and output via the Rust API and CLI. Plain
text retains its line endings and whitespace; Markdown exports its text
content and tabular data exports as delimited text. The standalone HTML tool
is separate from these Cargo feature profiles.

OCR uses local binaries and installed language data. Validation and
PDF-to-PDF copies do not invoke OCR. The Rust package has no third-party crate dependencies. The browser’s PDF image upload and the native raster conversion API are separate.
