# Omnifile

[![Crates.io](https://img.shields.io/crates/v/omnifile.svg)](https://crates.io/crates/omnifile)
[![Documentation](https://docs.rs/omnifile/badge.svg)](https://docs.rs/omnifile)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](./License)

**Omnifile** is a **Rust library and CLI** for parsing, validating,
analyzing, normalizing, rendering, and converting **CSV, HTML, INI, JSON, Markdown,
PDF, TOML, TXT, XML, and YAML**. PDML is available through its
native parser and the shared conversion API. See [feature profiles](docs/FEATURES.md) for file recognition and codec coverage.

The repository is under active implementation and is not yet ready for publication.
See [ComingSoon.md](ComingSoon.md) for the formats and capabilities still being completed.

The project is built around a single idea:

> Use a shared in-memory model for general conversion, or a native document
> tree when format-specific structure matters.

That is why the same facade can power flows such as:

- JSON → YAML
- XML → JSON
- CSV → TOML
- Markdown → HTML
- Markdown → PDF with document structure and available images
- file → analysis report → normalized output

---

## Why this crate exists

Most format libraries expose completely different APIs and data models. Omnifile
reduces that friction by centralizing the public surface in `omnifile::api`.

You use one import path to:

- `parse` source content
- `validate` or `strict_validate` it
- `analyze` warnings and structure
- `render` it back out
- `convert` it to another format

The default desktop build has no third-party Rust dependencies. Optional source-code features use Tree-sitter grammars. Builds on the Rust **2024** edition.

---

## Supported formats

| Format   | Parse | Validate | Render | Strict validate | Notes |
|----------|:-----:|:--------:|:------:|:---------------:|-------|
| CSV      | ✓ | ✓ | ✓ | ✓ | Tabular; potentially lossy for nested data |
| HTML     | ✓ | ✓ | ✓ | ✓ | Lightweight structural parser, not a browser engine |
| INI      | ✓ | ✓ | ✓ | ✓ | Section / key / value model |
| JSON     | ✓ | ✓ | ✓ | ✓ | Duplicate-key checks available in strict mode |
| Markdown | ✓ | ✓ | ✓ | ✓ | Includes inline and section helpers |
| PDF      | ✓ | ✓ | ✓ | ✓ | Experimental; lightweight inspection/conversion parser |
| TOML     | ✓ | ✓ | ✓ | ✓ | Limit-aware parsing |
| XML      | ✓ | ✓ | ✓ | ✓ | Structural parser with strict validation helpers |
| YAML     | ✓ | ✓ | ✓ | ✓ | Mapping / sequence / scalar model with strict checks |

---

## Installation

From a local checkout, start with `cargo run`. For a registry release,
select the version actually published. Example dependency declaration:

```toml
[dependencies]
omnifile = "0.0.1"
```

Or with Cargo:

```sh
cargo add omnifile
```

---

## Feature profiles

The default build uses the desktop profile: TXT, CSV, HTML, INI, JSON,
Markdown, PDF, PDML, TOML, XML and YAML. To select it explicitly, use:

~~~sh
cargo build --no-default-features --features desktop
~~~

TXT is UTF-8 plain text, with native library and CLI support.
The full profile adds CAD, code, mesh, media and MAO features. See [source code](docs/code/README.md) for per-language features and source exchange. WAV PCM and STL have native
readers and writers; FLAC and AIFF also have native audio readers and writers. Other registered
formats may not have a codec yet. See
[the feature matrix](docs/FEATURES.md) and [the browser runtime guide](docs/BROWSER_RUNTIME.md).

## Typed JSON and TOML

`omnifile::api::typed` converts between Rust types and `OmniValue` without
Serde. Implement `OmniSerialize` and `OmniDeserialize`, or use `omni_struct!`
for named fields. The typed API checks input structure and integer ranges; its
integer representation is signed 64-bit. It does not implement Serde traits
or derive macros.

## Format-specific parsing

The six shared formats (CSV, HTML, JSON, Markdown, TOML and YAML) provide
parsing with explicit resource limits. CSV also exposes
`CsvParser::next_record` for incremental reading.

`json::document` reads an owned JSON tree, preserves the spelling of numbers,
and can retrieve the original bytes of a top-level member. `yaml::document`
reads an owned tree from the supported YAML subset without changing the existing
lightweight `YamlValue` API. `json::schema` validates the schema subset used
by SciForge Parser profiles; resolve references before compilation. Unsupported
keywords and patterns return an error rather than being silently ignored.

## PDF scope

PDF support is experimental and included in desktop. Import follows the
active page tree through classic
cross-reference tables and cross-reference streams, including incremental
updates and compressed objects. It uses each page's font resources and reads
embedded `ToUnicode` mappings for page text. The `version` field is the header
version, not a catalog override. Extraction does not reconstruct layout or
interpret text in Form XObjects, and encrypted documents are not supported. PDF output paginates text and preserves arrows, check marks and tree
line drawing with built-in vector glyphs. Characters outside the supported
text and symbol sets are reported instead of silently replaced.


For PDF import or export in the browser, start the local Rust runtime with:

    cargo run --features pdf -- --serve

Open the loopback address printed in the terminal. The standalone
Omnifile.html cannot convert PDF by itself. The local browser keeps the PDF
as bytes and sends it only to that loopback runtime (16 MiB per conversion).
To request OCR in the browser, enter an
installed Tesseract language code in the optional OCR field. An empty field
extracts embedded text without attempting OCR.

Markdown exports use a paginated document layout with styled headings,
lists, tables and monospaced code. In the local browser, select the image
files referenced by the document or opt in to loading public HTTPS images.
The browser converts available images to bounded JPEG payloads. Omnifile
does not fetch URLs from its Rust runtime; unreachable images are marked in
the output and the browser reports how many need to be supplied locally.
The command-line Markdown export does not retrieve linked images.

### Scanned PDFs (optional OCR)

With PDF support enabled, provide Poppler's `pdftoppm` and Tesseract
in `PATH`, with the requested language data installed. There are no new Cargo
dependencies. OCR runs locally, with no page images written to disk.

```sh
OMNIFILE_NO_BROWSER=1 cargo run --features pdf -- --ocr fra+eng document.pdf pdf json
```

In Rust, use `omnifile::api::convert_pdf_with_ocr(input, format, "fra+eng")`.
The normal conversion never runs these tools. The OCR path preserves embedded
text and only renders pages where Omnifile extracts no text. It does not
recognize scanned regions on pages that already contain extractable text, or
produce a searchable copy of the source PDF.

## Quick start

### 1. Parse, validate, and convert through `omnifile::api`

```rust
use omnifile::api::{convert_str, parse, strict_validate, validate, Format};

let json = r#"{"name":"omnifile","version":"0.0.1"}"#;

let value = parse(Format::Json, json)?;
validate(Format::Json, json)?;
strict_validate(Format::Json, json)?;

let yaml = convert_str(json, Format::Json, Format::Yaml)?;
assert!(yaml.contains("name: omnifile"));
# let _ = value;
# Ok::<(), omnifile::api::ConvertError>(())
```

### 2. Work with untrusted input using explicit limits

```rust
use omnifile::api::{JsonLimits, DEFAULT_JSON_LIMITS};

let limits = JsonLimits {
    max_depth: 8,
    max_node_count: 256,
    ..DEFAULT_JSON_LIMITS
};

let parsed = limits.parse(br#"{"ok":true}"#)?;
# let _ = parsed;
# Ok::<(), Box<dyn std::error::Error>>(())
```

### 3. Inspect an input before converting it

```rust
use omnifile::api::{analyze, Format};

let report = analyze(Format::Csv, "name,age\nAlice,30\nBob")?;
assert!(report.valid);
assert!(!report.warnings.is_empty());
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## Which API should you use?

| Goal | Recommended API |
|------|-----------------|
| Parse a string into the shared model | `parse(fmt, input)` |
| Parse raw bytes or binary data | `parse_bytes(fmt, input)` |
| Quickly check syntax / structure | `validate(fmt, input)` |
| Enforce stronger semantic checks | `strict_validate(fmt, input)` |
| Convert from one format to another | `convert(...)` / `convert_str(...)` |
| Normalize output for stable formatting | `normalize(...)` / `format_content(...)` |
| Get warnings, tags, and structural metrics | `analyze(...)` |
| Read from streams or files | `parse_reader`, `write_writer`, `convert_file`, ... |

### `validate` vs `strict_validate`

| Function | What it answers |
|----------|-----------------|
| `validate(...)` | "Can this input be parsed structurally?" |
| `strict_validate(...)` | "Is this input also free from stricter semantic issues?" |

Strict validation is where Omnifile catches things like:

- duplicate JSON or YAML keys
- inconsistent CSV rows
- malformed XML comment bodies
- non-sequential Markdown ordered lists

---

## CLI usage

The crate also ships a binary wrapper that uses the same library internally and
can open a local preview UI.

```sh
# Launch the demo / preview flow
omnifile

# Convert a file with explicit source and target formats
omnifile data.json json yaml

# Let the format be detected from the extension
omnifile config.toml

# Force plain stdout output instead of a browser launch
OMNIFILE_NO_BROWSER=1 omnifile sample.json json yaml
```

JSON output is indented by default. Pass --compact before the input path for compact JSON.
When working from a local checkout, replace `omnifile` with `cargo run --`.

---

## Architecture

The repository is split into a small public facade plus format-specific internals.

```text
src/
├── lib.rs              crate root
├── main.rs             CLI / local preview runtime
├── api.rs              public, format-neutral facade
├── core/               internal conversion, geometry and typed adapters
├── desktop/            TXT, CSV, HTML, INI, JSON, Markdown, PDF, PDML, TOML, XML, YAML
├── cao/                STEP, IGES, BREP, Parasolid (Cargo group: cad)
├── mesh/               GLB, FBX, PLY, OBJ
├── media/              PNG, MP4, MP3
└── runtime/            local browser bridge
```

**Design rule:**

- `src/core/` contains the **public, format-neutral API** (facade only).
- `src/core/omni/` contains the **shared engine** (value model, errors, parser, writer).
- `src/<family>/<format>/` contains the **real parser implementation** for that format.
- Most conversions flow through `OmniValue`. Markdown-to-PDF uses the native Markdown tree.

For a full walkthrough, see [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md).

---

## Documentation

- [`docs/GETTING_STARTED.md`](./docs/GETTING_STARTED.md) — shortest path for first-time users
- [`docs/COOKBOOK.md`](./docs/COOKBOOK.md) — practical recipes for common tasks
- [`docs/USAGE.md`](./docs/USAGE.md) — usage guide with real workflows and examples
- [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) — workspace-level codebase analysis
- [`docs/DEVELOPER_GUIDE.md`](./docs/DEVELOPER_GUIDE.md) — maintainer-oriented internals
- [`docs/FORMAT_BEHAVIOR.md`](./docs/FORMAT_BEHAVIOR.md) — per-format behavior and trade-offs
- [`docs/core/api.md`](./docs/core/api.md) — detailed reference for the public facade
- [`docs/core/contracts.md`](./docs/core/contracts.md) — behavior guarantees and invariants
- [`docs/core/security.md`](./docs/core/security.md) — robustness and safety notes
- [`docs/core/omnivalue.md`](./docs/core/omnivalue.md) — shared data model
- [`docs/core/error.md`](./docs/core/error.md) — shared error handling model

The `tests/` folder doubles as documentation: it contains executable examples of
the intended API behavior.

---

## Limitations

Omnifile aims for **safe, predictable, dependency-free behavior**, not for
full browser-grade or spec-complete engines. Some conversions are intentionally
lossy:

- CSV cannot preserve arbitrary nested structures perfectly
- INI has a narrow section / key / value model
- Markdown and PDF are partly presentation-oriented formats
- converting through a shared model normalizes some source-specific details

If fidelity matters, call `analyze(...)` first and inspect
`AnalysisReport.warnings`.

---

## Verification

```sh
cargo fmt
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo doc --no-deps
```

---

## License

Licensed under the [MIT License](./License).

## Browser and PDF documentation

- [Local browser runtime and template scripts](docs/BROWSER_RUNTIME.md)
- [PDF layout, image assets and encoding](docs/desktop/pdf/writer.md)
- [PDML native parser](docs/desktop/pdml/parser.md)
- [TXT plain text](docs/desktop/txt/README.md)
- [Documentation by file format](docs/README.md)
