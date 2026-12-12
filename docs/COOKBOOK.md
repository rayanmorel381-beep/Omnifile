# Omnifile Cookbook

This page collects **practical recipes** you can copy into your own project.
It is intentionally example-driven and focused on real tasks rather than internal architecture.

---

## 1. Convert a JSON config file into YAML

```rust
use omnifile::api::{convert_file, Format};
use std::path::Path;

convert_file(
    Format::Json,
    Format::Yaml,
    Path::new("config.json"),
    Path::new("config.yaml"),
)?;
# Ok::<(), omnifile::api::ConvertError>(())
```

Use this when you want a simple file-to-file conversion with minimal code.

---

## 2. Normalize JSON before storing it in git

```rust
use omnifile::api::{format_content, Format};

let normalized = format_content(Format::Json, "{\"b\":true,\"a\":1}")?;
println!("{normalized}");
# Ok::<(), omnifile::api::ConvertError>(())
```

This is useful for:

- stable diffs
- prettier snapshots
- reproducible test fixtures

---

## 3. Reject suspicious user input early

```rust
use omnifile::api::{strict_validate, Format};

fn accept_json(input: &str) -> Result<(), omnifile::api::ConvertError> {
    strict_validate(Format::Json, input)
}
```

This is a better production default than blindly converting first.

---

## 4. Parse a file and inspect the resulting shape

```rust
use omnifile::api::{parse_file, Format, OmniValue};
use std::path::Path;

let value = parse_file(Format::Toml, Path::new("settings.toml"))?;

match value {
    OmniValue::Map(entries) => {
        println!("top-level entries: {}", entries.len());
    }
    other => {
        println!("root kind: {}", other.type_name());
    }
}
# Ok::<(), omnifile::api::ConvertError>(())
```

Use this when you want to inspect structure before deciding how to transform it.

---

## 5. Enforce small parser limits for safety-sensitive workflows

```rust
use omnifile::api::{YamlLimits, DEFAULT_YAML_LIMITS};

let limits = YamlLimits {
    max_depth: 8,
    max_mapping_len: 128,
    max_sequence_len: 128,
    ..DEFAULT_YAML_LIMITS
};

limits.validate(b"name: Alice\nroles:\n  - admin\n")?;
# Ok::<(), omnifile::api::YamlError>(())
```

This is useful for:

- sandboxed tools
- CI validation gates
- import pipelines handling unknown files

---

## 6. Extract section structure from Markdown

```rust
use omnifile::api::markdown_sections;

let md = br#"## Intro
Hello

## Details
More text"#;
let sections = markdown_sections(md)?;

assert_eq!(sections.len(), 2);
# Ok::<(), omnifile::api::ConvertError>(())
```

Use this when Markdown is treated as semi-structured content instead of just presentation.

---

## 7. Produce a quick HTML preview page

```rust
use omnifile::api::{parse, render_page, Format};

let value = parse(Format::Json, r#"{"title":"Hello"}"#)?;
let page = render_page(&value);

assert!(page.contains("<html"));
# Ok::<(), omnifile::api::ConvertError>(())
```

This is handy for:

- demos
- local previews
- internal tooling UIs

---

## 8. Use the CLI in automation without opening a browser

```sh
OMNIFILE_NO_BROWSER=1 cargo run -- sample.json json yaml
```

This is the easiest way to use the crate from shell scripts during local testing.

---

### Layout-preserving Markdown-to-PDF export

~~~bash
cargo run --features pdf -- --serve
~~~

Choose PDF (Rust). For local images, select the referenced files. For remote
badges, enable linked HTTPS images. A placeholder and a warning indicate
missing images. See [browser runtime and PDF images](BROWSER_RUNTIME.md).

## 9. Inspect conversion risks before running a batch job

```rust
use omnifile::api::{analyze, Format};

let report = analyze(Format::Csv, "name,age\nAlice,30\nBob")?;

for warning in &report.warnings {
    println!("warning: {warning}");
}
# Ok::<(), omnifile::api::ConvertError>(())
```

This is especially useful when converting:

- CSV -> nested formats
- Markdown -> structured formats
- PDF -> anything more semantic than plain text/preview output

---

## 10. Decide which API to call

| You want to... | Call... |
|---|---|
| parse a string | `parse` |
| parse bytes | `parse_bytes` |
| validate quickly | `validate` |
| validate more strictly | `strict_validate` |
| convert text | `convert_str` |
| convert files | `convert_file` |
| write to a stream | `write_writer` |
| inspect warnings first | `analyze` |

If in doubt, start with `omnifile::api` and only drop to format-specific APIs when you need extra control.

---

## 11. Parse from a stream instead of a string

```rust
use omnifile::api::{parse_reader, Format};
use std::io::Cursor;

let mut reader = Cursor::new(br#"{"name":"Alice","active":true}"#);
let value = parse_reader(Format::Json, &mut reader)?;

assert_eq!(value.type_name(), "map");
# Ok::<(), omnifile::api::ConvertError>(())
```

This is useful for:

- HTTP bodies already buffered in memory
- CLI pipelines
- adapters built around `Read`

---

## 12. Capture converted output in memory

```rust
use omnifile::api::{convert_into_writer, Format};

let mut out = Vec::new();
convert_into_writer(
    Format::Json,
    Format::Yaml,
    br#"{"name":"Alice"}"#,
    &mut out,
)?;

let yaml = String::from_utf8(out).expect("yaml output should be utf-8");
assert!(yaml.contains("name: Alice"));
# Ok::<(), omnifile::api::ConvertError>(())
```

Use this when you want to send the converted bytes to:

- an HTTP response
- an archive builder
- another in-memory processing step

---

## 13. Validate a file before the expensive work starts

```rust
use omnifile::api::{validate_file, strict_validate_file, Format};
use std::path::Path;

let path = Path::new("config.yaml");
validate_file(Format::Yaml, path)?;
strict_validate_file(Format::Yaml, path)?;
# Ok::<(), omnifile::api::ConvertError>(())
```

This is a good pattern when you want a clear validation gate in CI or ingestion jobs.

---

## 14. Inspect a file and collect warnings before converting it

```rust
use omnifile::api::{analyze_file, Format};
use std::path::Path;

let report = analyze_file(Format::Csv, Path::new("users.csv"))?;
assert!(report.valid);

for warning in &report.warnings {
    assert!(!warning.trim().is_empty());
}
# Ok::<(), omnifile::api::ConvertError>(())
```

Use this when you want to log or surface risks before batch conversion.

---

## 15. Impose a one-off depth cap on untrusted JSON

```rust
use omnifile::api::{parse_max_depth, Format};

let result = parse_max_depth(Format::Json, r#"{"a":{"b":{"c":1}}}"#, 2);
assert!(result.is_err());
# Ok::<(), omnifile::api::ConvertError>(())
```

This is useful for:

- defensive parsing
- sandboxed tools
- rejecting unexpectedly deep payloads early

---

## 16. Write a parsed value directly to a file

```rust
use omnifile::api::{parse, write_file, Format};
use std::path::Path;

let value = parse(Format::Json, r#"{"name":"Alice"}"#)?;
write_file(Format::Yaml, &value, Path::new("output.yaml"))?;
# Ok::<(), omnifile::api::ConvertError>(())
```

Use this when you already have an `OmniValue` and do not want to reparse anything.

---

## 17. Extract simple descriptive tags without a full report

```rust
use omnifile::api::{describe, Format};

let tags = describe(Format::Json, r#"{"name":"Alice"}"#)?;
assert!(tags.iter().any(|tag| tag == "object"));
# Ok::<(), omnifile::api::ConvertError>(())
```

This is useful for small previews, labels, and quick summaries.

---

## 18. Flatten Markdown into plain text

```rust
use omnifile::api::markdown_text;

let text = markdown_text(b"# Title\n\nHello **world**")?;
assert!(text.contains("Title"));
assert!(text.contains("world"));
# Ok::<(), omnifile::api::ConvertError>(())
```

Use this when you care about readable text more than exact Markdown presentation.

---

## 19. Build a tiny HTML or XML helper fragment

```rust
use omnifile::api::{render_html_comment, render_xml_special};

let html_comment = render_html_comment("generated by omnifile");
let xml_sample = render_xml_special("note", "raw <x>", "xml-stylesheet", "href=\"style.xsl\"", "hello");

assert!(html_comment.contains("generated by omnifile"));
assert!(xml_sample.contains("<![CDATA["));
assert!(xml_sample.contains("xml-stylesheet"));
```

These helpers are handy for preview, escaping, and test fixtures.

---

## 20. Normalize byte input without converting formats

```rust
use omnifile::api::{normalize_bytes, Format};

let bytes = normalize_bytes(Format::Json, br#"{"a":1}"#)?;
let text = String::from_utf8(bytes).expect("json output should be utf-8");
assert!(text.contains("\"a\""));
# Ok::<(), omnifile::api::ConvertError>(())
```

This is useful when your pipeline already operates on bytes and you only want a normalized output form.

See also [Cargo feature profiles](FEATURES.md) and [the browser runtime](BROWSER_RUNTIME.md).

## Export a supported mesh or CAD drawing

~~~sh
omnifile model.obj obj json > mesh.json
omnifile drawing.dxf dxf csv > vertices.csv
~~~

Use `--features full` when building the CLI for these formats. JSON retains the
supported geometry model. The CSV output is a vertex table, not a mesh file.
See the [format support matrix](FORMAT_SUPPORT.md) before choosing an export.
