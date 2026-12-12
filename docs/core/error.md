# Error handling

The core facade reports failures through `ConvertError`.
It is designed to preserve both a **high-level reason** and **human-friendly location context**.

## `ConvertErrorKind`

```rust
pub enum ConvertErrorKind {
    ParseError(String),
    InvalidStructure(String),
    UnsupportedConversion,
}
```

| Variant | Meaning |
|---|---|
| `ParseError` | The input cannot be parsed in the selected format |
| `InvalidStructure` | The input is parseable but violates structural expectations |
| `UnsupportedConversion` | The requested conversion path is not supported |

## `ErrorContext`

```rust
pub struct ErrorContext {
    pub format: Option<&'static str>,
    pub offset: usize,
    pub line: usize,
    pub column: usize,
    pub snippet: Option<String>,
}
```

This context is attached when Omnifile can compute a precise location.

## Helpful methods

| Method | Description |
|---|---|
| `ConvertError::parse(msg)` | Build a parse error |
| `ConvertError::structure(msg)` | Build a structure error |
| `ConvertError::unsupported()` | Build an unsupported conversion error |
| `with_context(ctx)` | Attach line/column/snippet information |
| `message()` | Return the message, when available |
| `location()` | Return `(line, column)` if known |
| `snippet()` | Return the nearby source snippet if known |

## Display output

Errors are formatted for humans, for example:

```text
parse error: TrailingCharacters [json] at line 1, column 14 near `{"a":1}x`
```

## Recommended handling

```rust
use omnifile::api::{parse, Format};

let summary = match parse(Format::Json, "{\"a\":") {
    Ok(value) => value.type_name().to_owned(),
    Err(error) => {
        let where_ = error
            .location()
            .map(|(line, column)| format!("{line}:{column}"))
            .unwrap_or_else(|| "unknown".to_owned());
        format!("{} @ {}", error, where_)
    }
};

assert!(!summary.is_empty());
```

For libraries, prefer surfacing the original `ConvertError` directly so callers can inspect `message()`, `location()`, and `snippet()`.

The browser surfaces Rust errors from the local PDF route directly. A PDF
feature error, an unavailable OCR language, and a missing linked Markdown
image are different cases. The last can produce a marked PDF with a warning.

See [feature profiles](../FEATURES.md) and [the browser runtime](../BROWSER_RUNTIME.md).
