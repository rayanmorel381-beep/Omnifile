# Omnifile Architecture Guide

This document is a **workspace-level analysis** of the repository. It explains how the code is organized, where each responsibility lives, and where to start reading when you want to maintain or extend the project.

---

## 1. Repository layout at a glance

```text
Cargo.toml          crate metadata and build targets
build.rs            build-time helpers
src/                library and binary source code
tests/              integration and regression tests
docs/               human-readable project documentation
template/           browser preview HTML template
target/             generated build artifacts
```

The project is a **single Rust crate** exposing:

- a **library** (`src/lib.rs`)
- a **binary** (`src/main.rs`)

The library is the real product; the binary is a thin runtime and demo/preview wrapper around it.

---

## 2. The main public entry point

### `src/lib.rs`

This file is intentionally small. It keeps the public surface narrow:

- the conversion engine is declared `pub(crate) mod core`
- the published facade is `pub mod api`

That means most downstream code should import from:

```rust
use omnifile::api::*;
```

This is a deliberate architectural choice: **one public facade, many internal parsers**.

---

## 3. What lives under `src/core/` and `src/core/omni/`

The internal `core` folder houses the shared engine under `src/core/omni/`.
The public facade lives in `src/api.rs`.

### `src/api.rs`

This is the **facade layer**.
It re-exports:

- the high-level operations (`parse`, `validate`, `convert`, `render`, `analyze`, ...)
- the shared data model (`OmniValue`)
- the shared error type (`ConvertError`)
- format-specific limit types and native values

If you want to understand what the crate promises publicly, start here.

### `src/core/omni/parser.rs`

This is the **routing and orchestration layer**.
It decides how format-neutral operations are dispatched to the actual format modules.

Typical responsibilities:

- dispatch `Format::Json` to the JSON parser
- attach shared error context
- normalize outputs
- build `AnalysisReport`
- drive `convert(from, to, input)` through a parse -> `OmniValue` -> render pipeline

### `src/core/omni/codec.rs`

Routes shared values and file bytes to native readers, validators and writers.
The high-level dispatcher keeps cross-format policy; format modules own native
syntax and container rules. [Compression](core/compression.md) and [OCR](core/ocr.md)
are shared primitives rather than duplicate format implementations.

### `src/core/omni/value.rs`

This defines the shared representation:

- `Null`
- `Bool`
- `Integer`
- `Float`
- `String`
- `Array`
- `Map`
- `Table`

This type is the bridge that makes cross-format conversion possible.

### `src/core/omni/errors.rs`

This defines the shared error model used by `omnifile::api`:

- `ConvertError`
- `ConvertErrorKind`
- `ErrorContext`

Its job is to hide format-specific internals behind stable, human-readable errors.

### `src/core/omni/writter.rs`

This contains helper logic for:

- rendering `OmniValue`
- counting nodes
- computing depth
- producing compact summaries
- writing a value back into a requested format

---

### Geometry and exchange errors

The shared CAO and mesh model is internal to src/core/omni/geometry.rs. Code outside
the crate imports its types through omnifile::api. The shared exchange errors
are centralized in src/core/omni/errors.rs, so media codecs do not import
the geometry model. Native containers that only preserve format bytes keep
their own document types and are not treated as decoded 3D models. The
`obj` and ASCII `dxf` LINE readers can export JSON through Omni.
OBJ, DXF and STL can export a CSV/TSV table of mesh-local points, including
the mesh ID, zero-based vertex index and declared unit. Faces stay in the
structured representation and are not present in the point table.

## 4. Common structure of each format module

Each file format has its own folder inside its source family:
- `src/desktop/`: text, office, PDF, PDML and ZIP packages
- `src/cao/`: STEP, IGES, BREP, Parasolid and DXF (Cargo group `cad`)
- `src/mesh/`: OBJ, STL, PLY, GLB, glTF, FBX and 3MF
- `src/media/`: raster, audio and video/container formats
- `src/mao/`: [music-production scaffolding](mao/README.md), outside shared dispatch

See the [format support matrix](FORMAT_SUPPORT.md) for the actual codec boundary.

Most of these folders share the same internal shape.

### `parser.rs`

The high-level parser and validator live here.
This file usually contains:

- the parser struct (`JsonParser`, `YamlParser`, ...)
- the limits struct (`JsonLimits`, `YamlLimits`, ...)
- default limit constants (`DEFAULT_JSON_LIMITS`, ...)
- `parse_*`, `validate_*`, and `strict_validate_*` helpers

### `lexer.rs`

The low-level scanning primitives live here.
This is where the parser consumes bytes, lines, or tokens safely.

### `value.rs`

This holds the **native value model** for that format.
Examples:

- `JsonValue`
- `XmlValue`
- `CsvValue`
- `MdNode`
- `PdfValue`

These types are useful when the caller wants format-specific semantics instead of the normalized `OmniValue` view.

### `writer.rs`

This is the serializer / renderer for the format.
It converts native or normalized structures back into text or bytes.

### Centralized diagnostics: `src/core/omni/errors.rs`

Format modules use Omni errors directly. When a format needs more precise diagnostic types, they are defined in the same central module:

- error kinds
- byte/line/column positioning helpers
- constructors for parser errors

### `lints.rs`

Where present, this file contains stricter semantic checks used by `strict_validate`.

### Format-specific helper modules

Some formats also need extra helpers:

- `json/number.rs` and `json/string.rs`
- `html/entity.rs`
- `markdown/inline.rs`
- `yaml/scalar.rs`

These modules isolate tricky sub-problems from the main parser.

---

## 5. How a conversion actually works

A conversion such as JSON -> YAML follows this path:

```text
core::convert
  -> core::parse_bytes(Format::Json, ...)
  -> json::parser
  -> native JSON value
  -> OmniValue
  -> core::render / serialize(Format::Yaml, ...)
  -> yaml::writer
```

This split is important because:

- parsers stay format-specific
- conversion logic stays format-neutral
- shared rules such as error mapping and warnings live in one place

---

## 6. Validation pipeline

### Basic validation

`validate` answers:

> “Can this document be parsed structurally?”

### Strict validation

`strict_validate` adds tighter checks from format-specific rules and lint helpers.
Examples visible in the test suite include:

- duplicate JSON keys
- duplicate YAML keys
- inconsistent CSV rows
- invalid XML comment bodies
- non-sequential Markdown lists

This is why strict validation belongs partly to `core` and partly to each format folder.

---

## 7. The binary runtime in `src/main.rs`

The binary is not a second implementation of the parser. It is a **thin wrapper** around the library.

Responsibilities of `src/main.rs`:

- parse command-line arguments
- detect or accept explicit source/target formats
- call `omnifile::api::convert`
- optionally start a local HTTP server
- render a browser preview page from `template/template.html`

So if you are fixing parsing or conversion behavior, you almost always want `src/core/` and `src/<family>/<format>/...`, not the CLI file.

---

### Browser and PDF boundaries

The template is a browser frontend, not just a page layout. build.rs
inlines the browser scripts into Omnifile.html. The CLI serves the HTML
through its loopback runtime; PDF controls depend on build features.
Cross-format routing belongs in src/core/omni/. Its PDF adapter maps Markdown
blocks to format-neutral layout input for src/desktop/pdf/layout.
The PDF parser builds a document from native structure; the reader tracks
per-page text and graphics state, and the writer serializes positioned elements.
Omni coordinates the all-page OCR path. The PDF rasterizer renders pages and
shared OCR recognizes the raster images.
The browser may supply image bytes, but does not implement PDF serialization.

## 8. Why the tests matter so much in this workspace

The `tests/` folder acts as both:

1. a regression suite
2. real usage documentation in executable form

Useful starting points:

- `tests/core_api.rs` — end-to-end examples of the public facade
- `tests/conversion.rs` — conversion behavior and stability
- `tests/json.rs`, `tests/xml.rs`, etc. — format-specific expectations

If you want to understand intended behavior, these tests are often the fastest path.

---

## 9. Where to start reading depending on your goal

| Goal | Best starting files |
|---|---|
| Understand the public API | `src/api.rs`, `ReadMe.md`, `docs/core/api.md` |
| Understand conversion flow | `src/core/omni/parser.rs`, `src/core/omni/value.rs`, `src/core/omni/writter.rs` |
| Understand a specific format parser | `src/<family>/<format>/parser.rs`, then `lexer.rs`, `value.rs`, `writer.rs` |
| Understand validation rules | `src/<family>/<format>/parser.rs`, `src/<family>/<format>/lints.rs`, `tests/<format>.rs` |
| Understand CLI/browser behavior | `src/main.rs`, `template/template.html` |
| Audit error handling | `src/core/omni/errors.rs` |

---

## 10. Design trade-offs to keep in mind

Omnifile prefers:

- a small public surface
- no external dependencies
- stable behavior over maximal spec coverage
- deterministic output when possible
- explicit resource limits for safer parsing

Because of that, some formats are intentionally simplified or lossy in conversion:

- CSV and INI cannot represent all nested data directly
- Markdown and PDF are partially presentation-oriented
- `OmniValue` normalizes differences instead of preserving every source nuance

This is a feature of the design, not an accident.

---

## 11. Summary

The workspace is organized around a clear split:

- **`api`** = public facade; **`core`** = shared internal logic
- **format modules** = real parsers, writers, native values, and diagnostics
- **tests** = executable specification of expected behavior
- **main binary** = local runtime / preview wrapper

If you keep that mental model in mind, the codebase becomes much easier to navigate and maintain.

See also [Cargo feature profiles](FEATURES.md) and [the browser runtime](BROWSER_RUNTIME.md).

STEP and IGES keep their original bytes in native document types. Their native
readers expose only the decoded point/straight-edge subset through `geometry()`;
this does not imply full CAD or topology support. STEP straight edges resolve
the `EDGE_CURVE` endpoints rather than treating a LINE direction as a point.
PDF and ZIP are two users of the [shared compression module](core/compression.md),
which is also used by raster and audio codecs.
