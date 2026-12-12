# Getting Started with Omnifile

This page is the fastest path from **zero** to a **working integration**.
If you are new to the crate, start here before reading the deeper architecture or audit documents.

---

## Who this guide is for

Use this page if you want to:

- parse a document successfully in a few minutes
- convert between two supported formats
- validate files before accepting them
- understand which API to call first
- use the CLI without reading the entire codebase

---

## 1. Add the crate to your project

If Omnifile lives next to your own project in a workspace or monorepo:

```toml
[dependencies]
omnifile = { path = "../omnifile" }
```

Omnifile is intentionally lightweight:

- no external runtime dependencies
- Rust edition `2024`
- one main import surface: `omnifile::api`

---

## 2. The one import most users need

```rust
use omnifile::api::{
    analyze, convert_str, parse, strict_validate, validate, Format,
};
```

You do **not** need to import from every format folder unless you want low-level access.
For most applications, `omnifile::api` is enough.

---

## 3. First successful parse

If you only want one first success, use JSON because it maps very naturally to the shared `OmniValue` representation.

```rust
use omnifile::api::{parse, Format, OmniValue};

let value = parse(Format::Json, r#"{"name":"Alice","ok":true}"#)?;

match value {
    OmniValue::Map(entries) => {
        assert!(entries.iter().any(|(k, _)| k == "name"));
    }
    _ => unreachable!("a JSON object should parse into OmniValue::Map"),
}
# Ok::<(), omnifile::api::ConvertError>(())
```

If that works, your basic integration is set up correctly.

---

## 4. Validate before you trust input

Omnifile gives you two levels of checking:

### `validate`

Use this when you want a quick answer to:

> “Can this input be parsed structurally?”

### `strict_validate`

Use this when you want stronger safety and consistency checks.
It catches things like:

- duplicate JSON/YAML keys
- inconsistent CSV rows
- malformed XML comment structure
- suspicious Markdown list numbering

```rust
use omnifile::api::{strict_validate, validate, Format};

validate(Format::Json, "{\"a\":1}")?;
assert!(strict_validate(Format::Json, "{\"a\":1,\"a\":2}").is_err());
# Ok::<(), omnifile::api::ConvertError>(())
```

If you accept files from users, APIs, or external systems, `strict_validate` is usually the better gate.

---

## 5. Convert between formats

This is the most common real-world use case.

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

The same pattern works for many pairs:

- JSON -> TOML
- XML -> JSON
- Markdown -> HTML
- CSV -> JSON

Remember that some pairs are intentionally **lossy**. For example, CSV cannot preserve arbitrary deep nesting perfectly.

---

## 6. Inspect an input before converting it

If you want to know whether a conversion is likely to be safe or lossy, run `analyze` first.

```rust
use omnifile::api::{analyze, Format};

let report = analyze(Format::Csv, "name,age\nAlice,30\nBob")?;

assert!(report.valid);
assert!(!report.warnings.is_empty());
# Ok::<(), omnifile::api::ConvertError>(())
```

`AnalysisReport` gives you:

- validation status
- strict-validation status
- node count and depth
- lightweight tags
- warnings about lossiness or suspicious structure

This is especially useful in audit or migration tooling.

---

## 7. Use limits for untrusted or large input

Every parser exposes a limits struct so you can bound resource usage.
This matters when you parse:

- user uploads
- API payloads
- batch data from outside your control
- potentially adversarial input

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

If you only want to cap nesting temporarily, you can also use `parse_max_depth`.

---

## 8. Work with files and streams

You do not have to convert everything manually in memory.
The facade also supports file-based and stream-based workflows.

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

### Stream-based parsing and writing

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

## 9. Handle errors in a user-friendly way

When you use the public facade, failures come back as `ConvertError`.
Those errors can carry:

- the format name
- byte offset
- line and column
- a nearby snippet

```rust
use omnifile::api::{strict_validate, Format};

if let Err(err) = strict_validate(Format::Json, "{\"a\":1,\"a\":2}") {
    eprintln!("validation failed: {err}");

    if let Some((line, column)) = err.location() {
        eprintln!("line={line}, column={column}");
    }
}
```

This makes the crate practical for real applications, CLIs, and audit tools.

---

## 10. CLI quick start

The repository also ships a binary wrapper around the same library.

```sh
cargo run
cargo run -- input.json json yaml
cargo run -- config.toml
OMNIFILE_NO_BROWSER=1 cargo run -- sample.json json yaml
```

### What happens

- without arguments, a demo conversion flow is used
- with a file path, Omnifile reads and converts the file
- if a browser is available, a local preview UI can open
- with `OMNIFILE_NO_BROWSER=1`, output is written to stdout instead

---

### Open the local interface

~~~bash
cargo run -- --serve
cargo run --features pdf -- --serve
~~~

Use the address printed by the server. The first command keeps PDF disabled;
the second explicitly enables it. To include Markdown images, select local
files or opt into linked HTTPS images in the [browser runtime guide](BROWSER_RUNTIME.md).

## 11. Which document to read next

| If you want to... | Read this next |
|---|---|
| see practical copy/paste recipes | `docs/COOKBOOK.md` |
| understand the codebase structure | `docs/ARCHITECTURE.md` |
| maintain or extend the crate | `docs/DEVELOPER_GUIDE.md` |
| audit safety, limits, and verification | `docs/AUDIT.md` |
| inspect the public API in detail | `docs/core/api.md` |

---

## 12. Full tutorial: from unknown input to safe output

This is the complete beginner-friendly path for a realistic task.
Imagine that you receive a JSON file from outside your system and want to convert it to YAML safely.

### Step 1 — validate before trusting the content

```rust
use omnifile::api::{strict_validate, Format};

let input = r#"{"service":"api","port":8080}"#;
strict_validate(Format::Json, input)?;
# Ok::<(), omnifile::api::ConvertError>(())
```

Why first? Because validation gives you a clean failure point before you do any transformation work.

### Step 2 — inspect warnings and structure if needed

```rust
use omnifile::api::{analyze, Format};

let report = analyze(Format::Json, r#"{"service":"api","port":8080}"#)?;
assert!(report.valid);
assert!(report.strict_valid);
# Ok::<(), omnifile::api::ConvertError>(())
```

This step is especially useful in batch tools or audit pipelines.

### Step 3 — parse into the shared model

```rust
use omnifile::api::{parse, Format};

let value = parse(Format::Json, r#"{"service":"api","port":8080}"#)?;
assert_eq!(value.type_name(), "map");
# Ok::<(), omnifile::api::ConvertError>(())
```

At this point you can inspect or modify the in-memory structure if your application needs to.

### Step 4 — convert to the target format

```rust
use omnifile::api::{convert_str, Format};

let yaml = convert_str(
    r#"{"service":"api","port":8080}"#,
    Format::Json,
    Format::Yaml,
)?;

assert!(yaml.contains("service: api"));
# Ok::<(), omnifile::api::ConvertError>(())
```

### Step 5 — write to a file or stream

```rust
use omnifile::api::{convert_file, Format};
use std::path::Path;

convert_file(
    Format::Json,
    Format::Yaml,
    Path::new("service.json"),
    Path::new("service.yaml"),
)?;
# Ok::<(), omnifile::api::ConvertError>(())
```

### Recommended production sequence

For external or untrusted input, a good default workflow is:

1. `strict_validate`
2. `analyze`
3. `parse` if you need to inspect/transform in memory
4. `convert` / `render`
5. `write_file` or `write_writer`

That sequence is safe, easy to debug, and aligned with the architecture of the crate.

---

## 13. Final rule of thumb

If you are unsure which API to call, start with this sequence:

1. `validate` or `strict_validate`
2. `parse`
3. `analyze` if you need warnings or metrics
4. `convert` / `render` to produce output

That path matches how the crate itself is designed internally.

See also [Cargo feature profiles](FEATURES.md) and [the browser runtime](BROWSER_RUNTIME.md).
