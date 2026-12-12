# TOML — Error

[Rust source](../../../src/desktop/toml/error.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `toml` Cargo feature in the standard profile. Use the error kind and byte offset for diagnostics; the format-specific error can be adapted by the core facade.

## `TomlErrorKind`

Enumeration of TOML error types.

```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TomlErrorKind
```

### Variants

| Variant | Description |
|---|---|
| `Eof` | Unexpected end of file |
| `InvalidUtf8` | Invalid UTF-8 sequence |
| `InvalidKey` | Malformed key |
| `InvalidValue` | Malformed value |
| `InvalidString` | Malformed string literal |
| `InvalidNumber` | Malformed number |
| `InvalidDate` | Malformed date/time |
| `InvalidEscape` | Invalid escape sequence |
| `UnterminatedString` | Unclosed string |
| `UnterminatedArray` | Unclosed array |
| `UnterminatedInlineTable` | Unclosed inline table |
| `UnterminatedTable` | Unclosed table header |
| `DuplicateKey` | Duplicate key in table |
| `DuplicateTable` | Duplicate table header |
| `MaxDepthExceeded` | Maximum nesting depth exceeded |
| `MaxKeyLengthExceeded` | Maximum key length exceeded |
| `MaxStringLengthExceeded` | Maximum string length exceeded |
| `MaxArrayLengthExceeded` | Maximum array length exceeded |
| `MaxTableLengthExceeded` | Maximum table length exceeded |
| `MaxNodeCountExceeded` | Maximum node count exceeded |

## `TomlErrorPosition`

Human-readable (line/column) position of an error.

```
pub struct TomlErrorPosition {
    pub line: usize,
    pub column: usize,
}
```

## `TomlError`

TOML error containing the kind and the byte offset.

```
pub struct TomlError {
    pub kind: TomlErrorKind,
    pub offset: usize,
}
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(kind, offset) -> Self` | `pub(crate)` constructor |
| `fn line_column(&self, input: &[u8]) -> TomlErrorPosition` | Converts byte offset to line/column position |
