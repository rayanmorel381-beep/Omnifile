# Format Behavior Guide

This page explains how each supported format behaves in practice inside Omnifile.
It is meant for humans trying to answer questions like:

- “What shape will this parse into?”
- “What does strict validation catch?”
- “Will conversion be lossless?”
- “Which parts of the format are intentionally simplified?”

---

## Quick comparison

| Format | Best for | Shared shape | Common limitation |
|---|---|---|---|
| CSV | tables | `OmniValue::Table` | nested data becomes flattened or stringified |
| HTML | structural markup | `OmniValue::Map` / tree-like content | not a browser DOM engine |
| INI | simple config files | maps/sections | narrow key/value model |
| JSON | structured interchange | arrays/maps/scalars | strict mode may reject duplicate keys |
| Markdown | semi-structured text | document tree / textual output | presentation details can be lossy |
| PDF | lightweight inspection | summary + textual workflows | intentionally not full spec coverage |
| TOML | typed configuration | maps/arrays/scalars | still a constrained configuration format |
| XML | structural markup | tree-like maps/text | not a full XML ecosystem implementation |
| YAML | flexible config and documents | mappings/sequences/scalars | only a safer, constrained subset is targeted |

---

## CSV

### What it is good at

- header + row tables
- conversion to JSON arrays or map-like records
- validation of row consistency

### Native parsed view

CSV naturally maps to a table-like representation.
In the shared model this becomes `OmniValue::Table`.

### Strict validation catches

- inconsistent column counts
- empty header cells in strict workflows

### Caveat

CSV has no native representation for nested objects, arrays, or null semantics.
Those values must be flattened or stringified during conversion.

### Example

```rust
use omnifile::api::{parse, serialize, Format};

let csv = "name,age\nAlice,30\nBob,25\n";
let value = parse(Format::Csv, csv)?;
let json = serialize(Format::Json, &value)?;

assert!(json.contains("Alice"));
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## HTML

### What it is good at

- lightweight markup parsing
- preview generation
- structural validation of elements and attributes
- conversion between markup and the shared tree model

### Native parsed view

HTML is represented through `HtmlValue` internally and normalized through `OmniValue` for core workflows.

### Strict validation catches

- mismatched tags
- malformed structural cases
- invalid entity/comment patterns handled by the parser helpers

### Caveat

This is **not** a browser-grade DOM engine.
It does not try to simulate CSS, layout, script execution, or every edge of the HTML5 parsing algorithm.

### Example

```rust
use omnifile::api::{strict_validate, Format};

strict_validate(Format::Html, "<section><p>Hello</p></section>")?;
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## INI

### What it is good at

- simple config files with sections and key/value entries
- stable normalization
- conversion into a map-like representation

### Native parsed view

The parser emits `IniValue` entries and sections.
The core layer can then lift those into `OmniValue`.

### Caveat

INI is a deliberately narrow format.
Complex nested structures usually need to be collapsed into strings.

### Example

```rust
use omnifile::api::{convert_str, Format};

let ini = "[server]\nhost=localhost\nport=8080\n";
let json = convert_str(ini, Format::Ini, Format::Json)?;

assert!(json.contains("server"));
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## JSON

### What it is good at

- general-purpose structured data
- a clean fit for `OmniValue`
- predictable conversion to most other supported formats

### Native parsed view

`JsonValue` mirrors the usual JSON concepts:

- objects
- arrays
- strings
- booleans
- numbers
- null

### Strict validation catches

- duplicate object keys
- malformed strings or escapes
- structural problems not acceptable under stricter parsing

### Caveat

JSON is one of the cleanest source formats for Omnifile, but remember that target formats like CSV or INI may still be lossy.

### Example

```rust
use omnifile::api::{convert_str, Format};

let yaml = convert_str(r#"{"name":"Alice","active":true}"#, Format::Json, Format::Yaml)?;
assert!(yaml.contains("name: Alice"));
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## Markdown

### What it is good at

- headings and section extraction
- paragraphs and lists
- code blocks and block quotes
- inline emphasis, code spans, links, images, and simple inline math

### Native parsed view

Markdown is modeled as a tree of `MdNode` values with optional `MdMeta` metadata helpers.

### Strict validation catches

- inconsistent list numbering
- malformed table structures
- unterminated code-span or block constructs

### Caveat

Markdown is partly about presentation, so some conversions necessarily flatten or reinterpret the source.
That is normal and expected.

### Example

```rust
use omnifile::api::{convert_str, Format};

let md = "# Title\n\nSome paragraph.";
let html = convert_str(md, Format::Markdown, Format::Html)?;

assert!(html.contains("<h1>Title</h1>"));
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## PDF

PDF is enabled with the desktop profile. The native importer follows
cross-references and the page tree and extracts embedded text. `read_pdf_layout`
reports supported text origins and direct images; it does not reconstruct an
editable page. Conversion attempts local OCR on every page, with native and
recognized text kept separate when both are available.

Markdown-to-PDF is a distinct, structured export. It preserves headings,
styles, lists, code, tables, and available image bytes. For browser and
command-line examples see [PDF writing](desktop/pdf/writer.md) and
[the browser runtime guide](BROWSER_RUNTIME.md). PDML is routed through its [native reader](desktop/pdml/parser.md)
and the shared XML tree.

---

## TOML

### What it is good at

- typed configuration files
- stable key/value parsing
- arrays, tables, strings, booleans, and numbers

### Native parsed view

TOML maps well into the shared `OmniValue` tree, especially for configuration-style data.

### Caveat

TOML is more structured than INI but still primarily a configuration format, so not every arbitrary tree has a natural TOML form.

### Example

```rust
use omnifile::api::{parse, Format};

let toml = "[app]\nname = \"omnifile\"\n";
let value = parse(Format::Toml, toml)?;
assert_eq!(value.type_name(), "map");
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## XML

### What it is good at

- tree-structured markup
- element/attribute validation
- conversion to/from the shared representation

### Native parsed view

Internally, XML uses `XmlValue` and is then normalized through the core layer.

### Strict validation catches

- mismatched tags
- malformed comments
- multi-root issues in strict workflows

### Caveat

This is not a full validating XML processor with DTD/XSD support.
It is focused on well-formed structural parsing and conversion.

### Example

```rust
use omnifile::api::{strict_validate, Format};

strict_validate(Format::Xml, "<root><item>Hello</item></root>")?;
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## YAML

### What it is good at

- mapping/sequence/scalar documents
- human-oriented configuration
- conversion into the shared model

### Native parsed view

YAML uses a line-based parser plus scalar classification into `YamlValue`.

### Strict validation catches

- duplicate keys
- invalid indentation, including tab-based indentation
- limit overflows for depth or collection sizes

### Caveat

YAML is extremely broad as a full specification. Omnifile intentionally supports a safer, more predictable subset instead of every advanced feature.

### Example

```rust
use omnifile::api::{validate, Format};

validate(Format::Yaml, "name: Alice\nroles:\n  - admin\n")?;
# Ok::<(), omnifile::api::ConvertError>(())
```

---

## Choosing the right source format

If you want the smoothest conversion results, start from:

- **JSON** for general structured data
- **YAML** or **TOML** for configuration
- **CSV** for flat tables
- **Markdown** for content with headings and text

If you convert from a presentation-oriented or narrow format into something more structured, inspect `AnalysisReport.warnings` first so you understand possible lossiness.

---

## Recommended core calls by format

| Format | First call | Stronger check | Good follow-up |
|---|---|---|---|
| CSV | `validate` | `strict_validate` | `analyze` before converting to nested formats |
| HTML | `validate` | `strict_validate` | `render_page` for preview workflows |
| INI | `validate` | `strict_validate` | `convert_str(..., Format::Json)` for richer inspection |
| JSON | `parse` | `strict_validate` | `normalize` for stable output |
| Markdown | `validate` | `strict_validate` | `markdown_sections` or `markdown_text` |
| PDF | `strict_validate_bytes` | `analyze_bytes` | `read_pdf_layout` or text conversion with OCR |
| TOML | `parse` | `strict_validate` | inspect the resulting map-like tree |
| XML | `validate` | `strict_validate` | `describe` or `parse` for structural inspection |
| YAML | `validate` | `strict_validate` | `analyze` when accepting untrusted config |

A safe general workflow for external input is:

1. `strict_validate` or `strict_validate_bytes`
2. `analyze` or `analyze_bytes`
3. `parse`
4. `convert_str`, `render`, or `write_file` depending on your output path

Use the [format support matrix](FORMAT_SUPPORT.md) for Office, CAD, mesh,
media, ZIP and planned MAO coverage.
