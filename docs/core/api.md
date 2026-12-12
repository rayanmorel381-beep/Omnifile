# Core API guide

All items in this page are available from `omnifile::api`.
This is the **main facade** that most users should import.

---

## 1. What the facade is for

The core API exists so you do not have to learn nine different public entry points.
Instead, Omnifile gives you one consistent vocabulary:

- choose a `Format`
- `parse` / `validate` the input
- inspect the resulting `OmniValue`
- `render` or `convert` it

If you remember only one pattern, remember this one:

```rust
use omnifile::api::{parse, render, Format};

let value = parse(Format::Json, r#"{"name":"Alice"}"#)?;
let yaml = render(Format::Yaml, &value)?;
# let _ = yaml;
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## 2. `Format`

`Format` tells Omnifile which parser or writer to use.
See [format support](../FORMAT_SUPPORT.md) and the [registry in source](../../src/core/omni/format.rs)
for the current list. A known identifier does not guarantee a codec in the
current build or support for every destination.

Useful helpers:

| Method | Use it when... |
|---|---|
| `Format::ALL` | you want to iterate through every shared Format variant |
| `as_str()` | you need a stable lowercase identifier |
| `extensions()` | you want to show or match common filename extensions |
| `is_binary()` | you need to know whether byte-based I/O is required |
| `is_text()` | you want to treat the format as UTF-8 text |
| `from_extension(ext)` | you only know the extension string |
| `from_path(path)` | you want automatic detection from a file path |

Example:

```rust
use omnifile::api::Format;
use std::path::Path;

assert_eq!(Format::from_extension("yml"), Some(Format::Yaml));
assert_eq!(Format::from_path(Path::new("config.toml")), Some(Format::Toml));
assert!(Format::Pdf.is_binary());
```

---

## 3. Parsing APIs

### `parse(fmt, input)`

Use this when you already have **UTF-8 text** and want the normalized `OmniValue` tree.

```rust
use omnifile::api::{parse, Format, OmniValue};

let value = parse(Format::Json, r#"{"x":1,"y":true}"#)?;
assert!(matches!(value, OmniValue::Map(_)));
# Ok::<(), omnifile::api::ConvertError>(())
```

### `parse_bytes(fmt, input)`

Use this when the source comes from raw bytes or may be binary.
This is especially important for `Pdf`.

### `parse_reader(fmt, reader)` and `parse_file(fmt, path)`

Use these when you want Omnifile to read directly from a stream or file.
They are convenient for CLI tools and batch jobs.

### `parse_max_depth(fmt, input, depth)`

Use this when you want a temporary depth cap without constructing a custom limits struct.

---

## 4. Validation APIs

### `validate`

`validate` is the fast answer to:

> “Is this document structurally acceptable for the chosen format?”

### `strict_validate`

`strict_validate` adds stronger semantic checks and catches issues that are still technically parseable but suspicious or invalid for stricter workflows.

Typical strict checks include:

- duplicate keys in JSON or YAML
- inconsistent row widths in CSV
- malformed comment bodies in XML
- non-sequential ordered lists in Markdown

Example:

```rust
use omnifile::api::{strict_validate, validate, Format};

validate(Format::Json, "{\"a\":1}")?;
assert!(strict_validate(Format::Json, "{\"a\":1,\"a\":2}").is_err());
# Ok::<(), omnifile::api::ConvertError>(())
```

### Byte and file variants

The facade also provides:

- `validate_bytes`
- `validate_file`
- `strict_validate_bytes`
- `strict_validate_file`

Use them when your input does not naturally start as a `&str`.

---

## 5. Rendering and normalization APIs

Once you already have an `OmniValue`, you can write it back out with:

- `render(fmt, value)`
- `serialize(fmt, value)` — alias of `render`
- `format_bytes(fmt, value)`
- `write_writer(fmt, value, writer)`
- `write_file(fmt, value, path)`

If you start from source text and just want the normalized version of the *same* format, use:

- `format_content(fmt, input)`
- `normalize(fmt, input)`
- `normalize_bytes(fmt, input)`

This is useful for stable snapshots and deterministic output in tests.

---

## 6. Conversion APIs

### `convert` and `convert_str`

These are the most important cross-format helpers.

```rust
use omnifile::api::{convert_str, Format};

let xml = convert_str(
    r#"{"name":"Alice","meta":{"active":true}}"#,
    Format::Json,
    Format::Xml,
)?;

assert!(xml.contains("<name>Alice</name>"));
# Ok::<(), omnifile::api::ConvertError>(())
```

### `convert_reader`, `convert_file`, `convert_into_writer`

These variants are intended for:

- stream pipelines
- file-based tooling
- automation scripts
- batch conversions

### `from_*_to_*` helpers

The facade also generates convenience wrappers such as:

- `from_json_to_yaml(...)`
- `from_csv_to_toml(...)`
- `from_xml_to_json(...)`

They all follow the same rule:

```text
from_<source>_to_<target>(input: &[u8]) -> Result<Vec<u8>, ConvertError>
```

They are useful when you want explicit function names in higher-level application code.

---

## 7. Analysis APIs

Use `analyze` when you need more than pass/fail.
It returns an `AnalysisReport` describing:

- whether basic validation succeeded
- whether strict validation succeeded
- input size
- whether the format is binary
- root kind
- node count
- maximum depth
- tags
- warnings

Example:

```rust
use omnifile::api::{analyze, Format};

let report = analyze(Format::Csv, "name,age\nAlice,30\nBob")?;
assert!(report.valid);
assert!(!report.strict_valid);
assert!(!report.warnings.is_empty());
# Ok::<(), omnifile::api::ConvertError>(())
```

Use `describe`, `describe_bytes`, and `describe_file` when you only want the lightweight tags.

---

## 8. Markdown helpers

The facade exposes a few Markdown-specific helpers because Markdown is often used as semi-structured content:

- `markdown_metadata(input)`
- `markdown_sections(input)`
- `markdown_text(input)`
- `validate_inline_markdown(input)`

Use them when you want to extract document structure instead of merely converting formats.

---

## 9. HTML / XML helpers

These helpers are mainly convenience functions for preview or escaping workflows:

- `render_page(value)` — creates a styled HTML preview page
- `render_html_comment(text)` — wraps safe HTML comments
- `render_xml_special(text)` — escapes XML-sensitive text

---

## 10. Value inspection helpers

These helpers live in the facade because they are commonly useful after parsing:

| Function | Purpose |
|---|---|
| `compact_string(value)` | short human-readable summary |
| `is_scalar(value)` | checks whether a node is a leaf |
| `is_container(value)` | checks whether a node contains children |
| `is_empty(value)` | checks whether it carries payload |
| `node_count(value)` | counts total nodes in the tree |
| `value_depth(value)` | measures nesting depth |

These are especially useful for diagnostics, previews, and analysis tooling.

---

## 11. Format-specific re-exports

The core facade intentionally re-exports the most useful format-specific items so that users do not need to import from internal modules.

Examples include:

- limits: `JsonLimits`, `YamlLimits`, `CsvLimits`, ...
- defaults: `DEFAULT_JSON_LIMITS`, `DEFAULT_HTML_LIMITS`, ...
- native values: `JsonValue`, `XmlValue`, `MdNode`, `PdfValue`, ...
- low-level parse helpers: `parse_json`, `parse_xml`, `parse_md`, ...

This keeps the public experience simple while preserving access to more advanced controls.

---

## 12. Error model

All format-neutral operations return `ConvertError`.
This is what you should handle in application code when you work through `omnifile::api`.

`ConvertError` deliberately groups errors into broad categories so callers do not need to understand every format-specific error type.

---

## 13. More copy/paste examples for individual helpers

### `parse_reader`

Use this when the input already comes from a stream-like source.

```rust
use omnifile::api::{parse_reader, Format};
use std::io::Cursor;

let mut reader = Cursor::new(br#"{"service":"api","enabled":true}"#);
let value = parse_reader(Format::Json, &mut reader)?;

assert_eq!(value.type_name(), "map");
# Ok::<(), omnifile::api::ConvertError>(())
```

### `write_writer`

Use this when you want the converted output in memory instead of writing a file immediately.

```rust
use omnifile::api::{parse, write_writer, Format};

let value = parse(Format::Json, r#"{"name":"Alice"}"#)?;
let mut out = Vec::new();
write_writer(Format::Yaml, &value, &mut out)?;

let rendered = String::from_utf8(out).expect("yaml output should be utf-8");
assert!(rendered.contains("name: Alice"));
# Ok::<(), omnifile::api::ConvertError>(())
```

### `validate_file`

Use this when you want a quick disk-based gate before your real processing pipeline.

```rust
use omnifile::api::{validate_file, Format};
use std::path::Path;

validate_file(Format::Toml, Path::new("settings.toml"))?;
# Ok::<(), omnifile::api::ConvertError>(())
```

### `convert_file`

Use this when you want direct file-to-file conversion with almost no boilerplate.

```rust
use omnifile::api::{convert_file, Format};
use std::path::Path;

convert_file(
    Format::Json,
    Format::Yaml,
    Path::new("input.json"),
    Path::new("output.yaml"),
)?;
# Ok::<(), omnifile::api::ConvertError>(())
```

### `parse_max_depth`

Use this when you want a one-off nesting limit for untrusted or potentially abusive input.

```rust
use omnifile::api::{parse_max_depth, Format};

let result = parse_max_depth(Format::Json, r#"{"a":{"b":{"c":1}}}"#, 2);
assert!(result.is_err());
# Ok::<(), omnifile::api::ConvertError>(())
```

### `markdown_metadata` and `markdown_sections`

Use these when Markdown is content you want to inspect, not just render.

```rust
use omnifile::api::{markdown_metadata, markdown_sections};

let md = br#"title: Demo

## Intro
Hello world
"#;

let meta = markdown_metadata(md)?;
let sections = markdown_sections(md)?;

assert!(meta.is_some());
assert_eq!(sections.len(), 1);
# Ok::<(), omnifile::api::ConvertError>(())
```

### `render_page`

Use this when you want a quick HTML preview for demos or internal tools.

```rust
use omnifile::api::{parse, render_page, Format};

let value = parse(Format::Json, r#"{"title":"Preview"}"#)?;
let page = render_page(&value);

assert!(page.contains("<html"));
assert!(page.contains("Preview"));
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## 14. Helper-by-helper quick reference

| Helper | Input shape | Output shape | Best use case |
|---|---|---|---|
| `parse` | `&str` | `OmniValue` | ordinary UTF-8 text inputs |
| `parse_bytes` | `&[u8]` | `OmniValue` | binary or raw byte sources, especially PDF |
| `parse_reader` | `&mut impl Read` | `OmniValue` | stream-based ingestion |
| `parse_file` | `&Path` | `OmniValue` | file-driven tooling |
| `validate` | `&str` | `()` | quick structural gate |
| `strict_validate` | `&str` | `()` | stronger semantic checks before accepting data |
| `analyze` | `&str` | `AnalysisReport` | collect warnings, tags, depth, and node counts |
| `render` / `serialize` | `&OmniValue` | `String` | render an already parsed tree |
| `format_content` / `normalize` | source text | normalized `String` | stable snapshots and cleaned-up output |
| `format_bytes` / `normalize_bytes` | raw bytes or `OmniValue` | `Vec<u8>` | byte-oriented pipelines |
| `convert_str` | source `&str` | target `String` | simplest text-to-text conversion |
| `convert` | source `&[u8]` | target `Vec<u8>` | low-level byte conversion |
| `convert_file` | input file + output file | `()` | minimal-boilerplate file conversion |
| `convert_into_writer` | source bytes + `Write` | `()` | HTTP responses, archives, or in-memory sinks |
| `write_writer` / `write_file` | `&OmniValue` | `()` | serialize an existing value without reparsing |
| `describe` / `describe_bytes` | input content | `Vec<String>` | lightweight tags without full analysis reporting |
| `markdown_metadata` / `markdown_sections` / `markdown_text` | Markdown bytes | extracted structure | content workflows and document inspection |
| `render_page` | `&OmniValue` | HTML `String` | fast preview pages for demos or internal tools |

A practical rule of thumb:

1. start with `validate` or `strict_validate`
2. call `analyze` if you need warnings or metrics
3. call `parse` if you need to inspect or transform structure
4. call `render`, `convert_str`, or `write_*` when producing output

It also carries `ErrorContext` with:

- byte offset
- line and column
- optional snippet
- optional format label

That means user-facing error messages remain readable even when the underlying failure started inside a specific parser.

---

## 15. Recommended reading order

If you want to understand the code behind the API, follow this order:

1. `src/api.rs`
2. `src/core/omni/parser.rs`
3. `src/core/omni/value.rs`
4. `src/core/omni/errors.rs`
5. `tests/core_api.rs`
6. `tests/conversion.rs`

For a full codebase walkthrough, see `docs/ARCHITECTURE.md`.

Format::Pdf is a known format identifier even when the PDF implementation is disabled.
PDF is enabled with the desktop profile. PDML uses its native validation
and the shared XML tree. The registry also recognizes CAD, mesh and media
formats, whose unimplemented codecs return explicit errors. Markdown-to-PDF uses a native
document tree; the optional image-aware Rust entry point is
omnifile::api::convert_with_pdf_images.

See [feature profiles](../FEATURES.md) and [the browser runtime](../BROWSER_RUNTIME.md).

## PDF, raster, audio and archive entry points

- `read_pdf_layout(&[u8])` returns page media boxes, text origins where known,
  and direct-image matrices/bounds, in unrotated PDF user space.
- `convert_pdf_with_ocr(&[u8], Format, languages)` overrides the OCR language
  and treats local OCR tool failures as errors. Normal PDF conversion attempts
  OCR on every page. Native `parse_bytes` does not run OCR.
- `decode_image` / `encode_image` use the shared RGBA8 raster for supported
  PNG, JPEG and WebP files.
- `parse_aiff`, `write_aiff`, `parse_wav`, `write_wav`, `inspect_flac`,
  `decode_flac` and `write_flac` expose native integer-audio paths with the
  corresponding features.
- ZIP package inspection and reading use `omnifile::desktop::zip::ZipArchive`,
  not `api::Format`.

See [the support matrix](../FORMAT_SUPPORT.md) and [OCR behavior](ocr.md).
