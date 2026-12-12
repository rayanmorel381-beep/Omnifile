# Coming Soon

Planned features and improvements for Omnifile. This is a roadmap, not a feature matrix.

## Current implementation status

The project is intentionally unpublished while the remaining codecs are completed.
All conversions are being routed through `src/core/omni/`; format directories keep
only format-specific parsing and encoding details.

### In progress

- CAO: STEP, IGES, BREP, Parasolid and the complete DXF entity set.
- Mesh: GLB/glTF accessors, normals, UVs and materials; FBX; 3MF; PLY variants.
- Media: complete raster codecs, audio containers and video containers.
- Core conversion: loss-aware mesh, raster and container conversion through the Omni model.
- Verification: real fixtures from Blender, SolidWorks and FreeCAD across every enabled Cargo feature.

## Music production (MAO)

**Ableton Live (ALS) and FL Studio (FLP) are the first planned integrations.
Neither is available yet, and neither is scheduled for the near term.**
There is no release date or committed order between the two.

See [the MAO guide](docs/mao/README.md) for what exists today.

## New formats

- **BSON** — Binary JSON, used by MongoDB
- **MessagePack** — Binary serialization format
- **Protocol Buffers** — Schema-driven binary format (text representation)
- **Properties** — Java `.properties` key-value format
- **Env** — `.env` dotenv files
- **NDJSON** — Newline-delimited JSON (JSON Lines)

## Parser improvements

- **YAML** — Flow collections (`[...]`, `{...}`), block scalars (`|`, `>`), anchors and aliases (`&`, `*`)
- **TOML** — Multi-line basic strings (`"""..."""`), multi-line literal strings (`'''...'''`), datetime timezone support
- **HTML** — Full named entity resolution (`&nbsp;`, `&mdash;`, etc.)
- **PDF** — Broader filter and font coverage, Unicode beyond the built-in
  glyph set, and richer import; current PDF import does not reconstruct layout.
- **CAD, mesh and media** — Implement the codecs exposed as placeholders by their
  Cargo features before adding them to the shared conversion facade.
- **Markdown** — Footnotes, definition lists, task lists (`- [ ]` / `- [x]`)

## Core features

- **Streaming parsing** — Extend incremental input beyond the existing CSV record reader
- **Pretty-printing** — Configurable indentation for all writers (JSON, XML, HTML, etc.)
- **Schema validation** — Broader JSON Schema coverage and XML DTD/XSD validation
- **Diff** — Structural diff between two `OmniValue` trees
- **Query** — JSONPath / XPath-like query language over `OmniValue`

## Runtime

- **Syntax highlighting** — In-browser syntax highlighting for all formats
- **Bidirectional editing** — Edit input/output and see live conversion
- **Multi-file** — Convert batches of files

## Already available

The browser accepts dropped files. The PDF parser handles supported compressed
streams, multiple pages and font mappings, and exports Markdown with styled
layout and available images. JSON has an owned document API and a limited
schema validator. See the [format guide](docs/FORMAT_BEHAVIOR.md).

## Diagnostic hardware

- **ELM327 clone bring-up** — Make the cheap ELM327 v1.5 clone (USB CDC-ACM, VID:PID `0918:7104`) actually talk to a vehicle. It powers up (14 V stable), answers firmware commands (`ATI`, `AT@1`) and accepts protocol/header setup, but returns `NO DATA` on every CAN variant (`ATSP6`/`7`/`8`/`9`, 11/29-bit, 500/250k) and rejects passive monitoring (`ATMA` → `?`). The CAN transceiver looks non-functional. To investigate: alternative init / flow-control sequences, ISO-TP timing, detecting fake/dead transceivers, and gracefully flagging clones that can only disturb (never read) the bus. Until then: never multi-bitrate scan a real car (it injects error frames and trips dashboard lights).
