# Omnifile Usage Guide

This guide explains how to **use the crate in real code**, not just what the function names are.
If you only want one import surface, start from `omnifile::api`.

> If you are completely new to the project, read `docs/GETTING_STARTED.md` first and then come back here.

---

## 1. Mental model

Omnifile works in three steps:

1. **Parse** a source format into the shared `OmniValue` model.
2. **Inspect, validate, or analyze** that in-memory representation.
3. **Render or convert** it into another target format.

In other words:

```text
source bytes/text -> parser -> OmniValue -> renderer/writer -> output format
```

This design is why the same public API can convert:

- JSON -> YAML
- CSV -> TOML
- XML -> JSON
- Markdown -> HTML
- PDF -> textual or preview-oriented output

---

## 2. Before you write code: choose the right entry point

For most users, the right answer is:

- use `omnifile::api` for application code
- use `validate` or `strict_validate` before trusting external input
- use `analyze` when you want warnings before conversion
- use a `{Format}Limits` type when you need tighter resource bounds

You only need to import from `src/<family>/<format>/...`-style modules when you specifically want format-native values such as `JsonValue`, `HtmlValue`, `MdNode`, or `PdfValue`.

## 3. The main facade to import

```rust
use omnifile::api::{
    analyze, convert, convert_str, parse, render, strict_validate, validate, Format,
};
```

For most applications, `omnifile::api` is enough. It re-exports:

- the high-level functions (`parse`, `validate`, `convert`, ...)
- the shared value type (`OmniValue`)
- the shared error type (`ConvertError`)
- the per-format limits (`JsonLimits`, `YamlLimits`, `CsvLimits`, ...)

---

## 4. Parse and inspect structured content

Use `parse` when your input is valid UTF-8 text and you want the common `OmniValue` tree.

```rust
use omnifile::api::{parse, Format, OmniValue};

let value = parse(Format::Json, r#"{"name":"omnifile","ok":true}"#)?;

match value {
    OmniValue::Map(entries) => {
        assert!(entries.iter().any(|(k, _)| k == "name"));
    }
    _ => unreachable!("a JSON object should parse into OmniValue::Map"),
}
# Ok::<(), omnifile::api::ConvertError>(())
```

### When to use `parse_bytes`

Use `parse_bytes` when:

- the input may be binary
- you are reading raw file contents
- the format is `Pdf`

```rust
use omnifile::api::{parse_bytes, Format};

let raw = br#"{"answer":42}"#;
let value = parse_bytes(Format::Json, raw)?;
# let _ = value;
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## 5. Validate vs strict validate

Omnifile intentionally provides **two levels of validation**.

### `validate`

Use this for a quick answer to:

> “Is this input structurally parseable?”

```rust
use omnifile::api::{validate, Format};

validate(Format::Json, "{\"a\":1}")?;
# Ok::<(), omnifile::api::ConvertError>(())
```

### `strict_validate`

Use this when you want stronger checks such as:

- duplicate keys
- malformed markup edge cases
- inconsistent CSV structure
- stricter Markdown / XML / YAML rules

```rust
use omnifile::api::{strict_validate, Format};

let bad = "{\"name\":\"Alice\",\"name\":\"Bob\"}";
assert!(strict_validate(Format::Json, bad).is_err());
# Ok::<(), omnifile::api::ConvertError>(())
```

### Rule of thumb

| Need | API |
|---|---|
| Fast syntax check | `validate` |
| Safer gate before import / migration / conversion | `strict_validate` |
| Extra insight and warnings | `analyze` |

---

## 6. Convert between formats

### Simple string-to-string conversion

```rust
use omnifile::api::{convert_str, Format};

let yaml = convert_str(
    r#"{"name":"Alice","age":30}"#,
    Format::Json,
    Format::Yaml,
)?;

assert!(yaml.contains("name: Alice"));
# Ok::<(), omnifile::api::ConvertError>(())
```

### Byte-based conversion

```rust
use omnifile::api::{convert, Format};

let out = convert(Format::Json, Format::Toml, br#"{"app":{"name":"omnifile"}}"#)?;
let toml = String::from_utf8(out).unwrap();
assert!(toml.contains("[app]"));
# Ok::<(), omnifile::api::ConvertError>(())
```

### File-to-file conversion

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

---

## 7. Re-render the same format

If you want normalized output in the same format, use:

- `render(fmt, &value)` when you already have `OmniValue`
- `format_content(fmt, input)` when starting from source text
- `normalize` / `normalize_bytes` for stable formatting

```rust
use omnifile::api::{format_content, normalize_bytes, Format};

let pretty = format_content(Format::Json, "{\"b\":true,\"a\":1}")?;
let normalized = normalize_bytes(Format::Yaml, b"z: 1\na: 2\n")?;

assert!(pretty.contains("\"a\""));
assert!(String::from_utf8(normalized).unwrap().starts_with("a: 2"));
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## 8. Analyze an input before converting it

`analyze` is useful when you want to know more than “valid / invalid”.
It returns an `AnalysisReport` with:

- validation status
- strict-validation status
- node count
- depth
- tags
- warnings about lossiness or large inputs

```rust
use omnifile::api::{analyze, Format};

let report = analyze(Format::Csv, "name,age\nAlice,30\nBob")?;
assert!(report.valid);
assert!(!report.strict_valid);
assert!(!report.warnings.is_empty());
# Ok::<(), omnifile::api::ConvertError>(())
```

This is a good pre-flight step before batch conversion jobs.

---

## 9. Limit parser resource usage

Each format has a `{Format}Limits` type with safe defaults. Use it when:

- parsing untrusted inputs
- enforcing small payload policies
- writing tests for edge cases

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

You can also apply a temporary depth override through the facade:

```rust
use omnifile::api::{parse_max_depth, Format};

let _ = parse_max_depth(Format::Toml, "[root.child]\nvalue = 1\n", 4)?;
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## 10. Use stream-based I/O

The core facade supports `Read` and `Write` so you do not have to load everything manually.

```rust
use omnifile::api::{parse_reader, write_writer, Format};
use std::io::Cursor;

let mut reader = Cursor::new(b"{\"name\":\"Alice\"}".to_vec());
let value = parse_reader(Format::Json, &mut reader)?;

let mut out = Vec::new();
write_writer(Format::Yaml, &value, &mut out)?;

assert!(String::from_utf8(out).unwrap().contains("name"));
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## 11. Handle errors in real applications

If you use Omnifile in a CLI, service, or import pipeline, you should surface the error context instead of just printing `Debug` output.

```rust
use omnifile::api::{strict_validate, Format};

match strict_validate(Format::Json, "{\"a\":1,\"a\":2}") {
    Ok(()) => println!("input accepted"),
    Err(error) => {
        eprintln!("validation failed: {error}");

        if let Some((line, column)) = error.location() {
            eprintln!("line: {line}, column: {column}");
        }

        if let Some(snippet) = error.snippet() {
            eprintln!("near: {snippet}");
        }
    }
}
# Ok::<(), omnifile::api::ConvertError>(())
```

This is one of the reasons the crate carries `ErrorContext`: it is intended to be practical in real tools.

## 12. Work directly with Markdown helpers

The Markdown implementation exposes extra helpers through the core facade:

- `markdown_metadata` — reads convention-based metadata blocks
- `markdown_sections` — extracts section groupings
- `markdown_text` — flattens Markdown into plain text
- `validate_inline_markdown` — validates inline spans only

These are useful when Markdown is used more as structured content than as presentation.

---

## 13. Native format values vs `OmniValue`

Omnifile provides two styles of access:

1. **Format-neutral** access through `OmniValue`
2. **Format-native** access through `JsonValue`, `XmlValue`, `MdNode`, `PdfValue`, etc.

Use the native values when you need parser-specific details.
Use `OmniValue` when you want cross-format processing.

---

## 14. CLI usage

The binary is a convenience wrapper around the same library.

```sh
cargo run
cargo run -- input.json json yaml
cargo run -- config.toml
```

Behavior:

- without arguments, it launches a demo conversion flow
- with an input file, it converts using the specified or detected format
- if a desktop browser is available, it opens the local preview UI
- if `OMNIFILE_NO_BROWSER=1` is set, it prints the result to stdout

```sh
OMNIFILE_NO_BROWSER=1 cargo run -- sample.json json yaml
```

---

### PDF export from Markdown

~~~bash
cargo run --features pdf -- --serve
OMNIFILE_NO_BROWSER=1 cargo run --features pdf -- ReadMe.md markdown pdf > Omnifile.pdf
~~~

The CLI form preserves document layout but does not retrieve images.
The browser form can send image bytes explicitly. Direct HTML mode cannot
perform PDF conversion. See [browser setup and image handling](BROWSER_RUNTIME.md).

## 15. Common beginner mistakes to avoid

- Do not assume every conversion is lossless.
- Do not skip validation when accepting external files.
- Do not use a text-only API for binary-oriented inputs such as PDF.
- Do not start with low-level format modules unless you actually need format-native values.

A good default production flow is:

1. `strict_validate`
2. `analyze`
3. `parse` or `convert`
4. `render` / `write_writer` / `convert_file`

## 16. Important caveats

Some conversions are intentionally **lossy**.
That is not a bug: it comes from the mismatch between the source and target data models.

Typical examples:

- CSV cannot preserve arbitrary nested objects cleanly
- INI cannot represent all arrays or null semantics directly
- Markdown and PDF are partly presentation-oriented formats

If fidelity matters, call `analyze` first and inspect `AnalysisReport.warnings`.

---

## 17. Where to look next

- `docs/GETTING_STARTED.md` — shortest route for first-time users
- `docs/COOKBOOK.md` — copy/paste recipes for everyday tasks
- `docs/ARCHITECTURE.md` — explains how the workspace is organized and how the code flows
- `docs/DEVELOPER_GUIDE.md` — explains how to read, debug, and extend the codebase
- `docs/FORMAT_BEHAVIOR.md` — explains what each format implementation is actually good at
- `docs/core/api.md` — detailed API reference with usage patterns
- `tests/core_api.rs` — real end-to-end examples used as regression tests
- `tests/conversion.rs` — concrete conversion expectations between formats

See also [Cargo feature profiles](FEATURES.md) and [the browser runtime](BROWSER_RUNTIME.md).

## Converting PDF text

~~~sh
omnifile input.pdf pdf json > document.json
omnifile --ocr eng+fra input.pdf pdf json > document.json
~~~

Conversion attempts OCR on all pages by default. For the second command,
install both language packs locally. `parse_bytes(Format::Pdf, ...)` extracts
native text without OCR; `read_pdf_layout` inspects supported positions.
`convert(Format::Pdf, Format::Pdf, ...)` validates and copies the original bytes.
See [OCR fields, limits and failure behavior](core/ocr.md).
