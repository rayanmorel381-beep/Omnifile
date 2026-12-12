# `OmniValue`

`OmniValue` is the shared representation used by Omnifile to normalize all supported formats.
Every conversion passes through this type.

## Variants

```rust
pub enum OmniValue {
    Null,
    Bool(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Array(Vec<OmniValue>),
    Map(Vec<(String, OmniValue)>),
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<OmniValue>>,
    },
}
```

## When each variant is used

| Variant | Typical source shapes |
|---|---|
| `Null` | JSON/YAML/TOML null-like values or absent placeholders |
| `Bool` | Booleans across structured formats |
| `Integer` / `Float` | Numeric values |
| `String` | Plain scalars or textual fallbacks |
| `Array` | JSON arrays, YAML sequences, Markdown document children |
| `Map` | JSON objects, YAML mappings, XML/HTML element maps |
| `Table` | Tabular data such as CSV |

## Accessor helpers

| Method | Description |
|---|---|
| `as_str()` | Borrow the inner string |
| `as_bool()` | Read a boolean |
| `as_integer()` | Read an integer |
| `as_float()` | Read a float |
| `as_array()` | Borrow array items |
| `as_map()` | Borrow key/value entries |
| `as_table()` | Borrow `(headers, rows)` |
| `is_null()` | Check for `Null` |
| `type_name()` | Returns `"null"`, `"bool"`, `"map"`, etc. |

## Notes on conversions

- `Table` is optimized for tabular formats such as CSV.
- `Map` preserves key ordering as stored by the parser/writer pipeline.
- Presentation-oriented formats such as Markdown and PDF may convert to textual fallbacks when the structure cannot be preserved exactly.

## Example

```rust
use omnifile::api::{parse, Format, OmniValue};

let value = parse(Format::Json, r#"{"name":"Omnifile","ok":true}"#)?;

match value {
    OmniValue::Map(entries) => {
        assert!(entries.iter().any(|(k, _)| k == "name"));
    }
    other => panic!("unexpected root kind: {}", other.type_name()),
}
# Ok::<(), omnifile::api::ConvertError>(())
```

The shared model is intentionally not an AST for every format. For exact JSON
number spelling use json::document; for structured Markdown-to-PDF export
pass the Markdown source to convert instead of flattening it into OmniValue.

See [feature profiles](../FEATURES.md) and [the browser runtime](../BROWSER_RUNTIME.md).
