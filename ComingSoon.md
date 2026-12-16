# Coming Soon

The [README](ReadMe.md) introduces Omnifile’s Rust API, command line and browser preview. This roadmap covers the rest of the project, including formats that only support some operations.

**Looking for a feature you can use today?** Check the [GitHub repository](https://github.com/rayanmorel381-beep/Omnifile), its [feature guide](https://github.com/rayanmorel381-beep/Omnifile/blob/main/docs/FEATURES.md) and the [format guides](https://github.com/rayanmorel381-beep/Omnifile/blob/main/docs/README.md). For a specific release, compare the [published versions](https://crates.io/crates/omnifile/versions) with the [API documentation](https://docs.rs/omnifile/). GitHub and the development checkout can be ahead of a release.

## Already available on GitHub

| Area | What you can do | Where the limits are |
| --- | --- | --- |
| Structured data | Parse, validate, inspect and write JSON, YAML, TOML, XML and INI. Use the JSON document API for owned values and strict checks for duplicate keys. | Converting through `OmniValue` can change formatting. JSON Schema support covers a subset. |
| Text and tables | Read and write CSV, TSV and UTF-8 TXT. Process CSV records incrementally. Convert Markdown to HTML and inspect PDML packet details. | A flat table cannot retain every nested structure. HTML parsing does not reproduce browser layout. |
| Documents and workbooks | Exchange text, headings and tables in DOCX and ODT. Read and write multiple sheets and typed cells in XLSX and ODS. | A workbook can retain a formula without calculating its result. Page layout and styling may change. |
| PDF and browser | Inspect pages, extract embedded text and export styled Markdown with images. Request local OCR for scanned pages. Drop files into the browser preview. | OCR requires local tools and language data. The standalone HTML page needs the native runtime for PDF conversion. |
| Archives and compression | Read stored and DEFLATE-compressed ZIP entries, verify CRCs and write stored entries. Office readers share this package support. | Use the native ZIP API for archive operations. |
| CAD and meshes | Extract supported OBJ faces and DXF lines, export vertex tables and read or write ASCII and binary STL. | Vertex tables omit face connectivity. A recognized CAD extension alone does not guarantee geometry import. |
| Images | Read and write pixels in supported PNG, baseline JPEG and static lossless WebP files. | Progressive JPEG, animation and other WebP profiles need separate support. |
| Audio | Exchange integer PCM in WAV and AIFF, lossless audio in FLAC and encoded Layer III frames in MP3. | Copying MP3 frames preserves compressed data without decoding it to PCM. |
| Video containers | Inspect and rebuild supported unfragmented MP4 and Matroska files while preserving encoded media. | Changing a container or moving its metadata does not re-encode the video. |

## Development work beyond the README

The following describes the working tree. Check the [manifest on GitHub](https://github.com/rayanmorel381-beep/Omnifile/blob/main/Cargo.toml) before using a feature in another project. A native reader can exist before the shared converter or CLI supports the same operation.

| Area | Implemented in the development checkout | Remaining work |
| --- | --- | --- |
| Core and desktop | JSON Lines helpers, incremental TXT input, YAML flow parsing and TOML multiline strings. | Extend streaming to more formats, cover YAML anchors and aliases, improve TOML timezone handling, and expose JSON Lines consistently through the CLI. |
| CAD | STEP and IGES import points and straight edges. The native DXF interface reads and writes lines. BREP and Parasolid can retain opaque source bytes. | Decode curves, surfaces, solids and assembly relationships. Extend DXF beyond lines and verify geometry against FreeCAD and SolidWorks exports. |
| Meshes | Geometry readers cover subsets of GLB and PLY. Native glTF input accepts an embedded base64 buffer. Native 3MF routines handle supported mesh packages. FBX handling is limited to the container. | Expand accessor, material, normal and UV coverage. Resolve external glTF buffers, decode FBX scenes and check round trips against Blender exports. |
| Images and media | TIFF handles selected single-page strips. SVG retains XML source. AAC, Ogg, Opus, M4A, MOV and WebM readers work with supported frames, pages or containers. | Expand image profiles, distinguish SVG validation from rendering, and test timing, track metadata and unsupported packet layouts across more files. |
| Source code | Optional grammars cover C, COBOL, C++, CUDA, Java, JavaScript, OpenCL, Python, Ruby, Rust, SQL, Swift, T-SQL and TypeScript. The analysis API exposes syntax, symbols, references and source spans. | Expand language-specific analysis and check that edits preserve source positions. Grammar builds require a C toolchain. |
| Network data | Parsers cover ARP, IPv4, IPv6, ICMP, TCP, UDP, DNS, HTTP, WebSocket frames, PCAP, PCAPNG, NetFlow v5 and basic HAR checks. | Extend record and option coverage, validate HAR structure more deeply and test malformed or truncated captures. |
| Browser runtime | The executable connects the local HTTP server to the PDF converter. HTTP and PDF remain separately selectable library features. | Add batch conversion, wider syntax highlighting and two-way editing. |
| Verification | A plain `cargo test` exercises the full development suite. MKV and MP4 tests build their inputs in memory. Production builds default to `desktop`. | Keep testing individual production features and add representative files from independent applications. |

## Music production (MAO)

The development tree defines project and track models and modules for Ableton Live, FL Studio, Cubase, Logic, REAPER, MIDI, MusicXML, presets, samples and stems. The shared reader currently tags an empty project with the requested format. The writer emits the project name. **These modules cannot yet import or export a working session.**

Ableton Live (ALS) and FL Studio (FLP) are the first planned integrations. The initial goal is to preserve tracks, clip positions and timing across a read/write cycle. Automation and plug-in state also need dedicated handling. No release date or order between ALS and FLP is committed.

## Further plans

- **Data formats** — BSON, MessagePack, Protocol Buffers text format, Java Properties and dotenv files.
- **Document fidelity** — More HTML named entities, Markdown footnotes, definition lists and task lists, plus broader PDF filter, font and Unicode coverage.
- **Validation** — Broader JSON Schema support and XML DTD/XSD checks.
- **Shared API** — Configurable indentation, structural differences and path queries for `OmniValue`. Report which fields a destination cannot preserve before conversion.

## Diagnostic hardware

- **ELM327 clone bring-up** — Make the cheap ELM327 v1.5 clone (USB CDC-ACM, VID:PID `0918:7104`) actually talk to a vehicle. It powers up (14 V stable), answers firmware commands (`ATI`, `AT@1`) and accepts protocol/header setup, but returns `NO DATA` on every CAN variant (`ATSP6`/`7`/`8`/`9`, 11/29-bit, 500/250k) and rejects passive monitoring (`ATMA` → `?`). The CAN transceiver looks non-functional. To investigate: alternative init / flow-control sequences, ISO-TP timing, detecting fake/dead transceivers, and gracefully flagging clones that can only disturb (never read) the bus. Until then: never multi-bitrate scan a real car (it injects error frames and trips dashboard lights).
