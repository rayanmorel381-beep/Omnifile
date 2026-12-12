# JSON — Error

[Rust source](../../../src/desktop/json/error.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `json` Cargo feature in the standard profile. Use the error kind and byte offset for diagnostics; the format-specific error can be adapted by the core facade.

## `JsonErrorKind`

Enumeration of JSON error types.

```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsonErrorKind
```

### Variants

| Variant | Description |
|---|---|
| `Eof` | Unexpected end of file |
| `InvalidUtf8` | Invalid UTF-8 sequence |
| `InvalidValue` | Unrecognized value |
| `InvalidNumber` | Malformed number literal |
| `InvalidString` | Malformed string literal |
| `InvalidEscape` | Invalid escape sequence in string |
| `InvalidUnicodeEscape` | Invalid `\uXXXX` escape |
| `UnterminatedString` | Unclosed string |
| `UnterminatedArray` | Unclosed array |
| `UnterminatedObject` | Unclosed object |
| `TrailingComma` | Trailing comma in array or object |
| `DuplicateKey` | Duplicate key in object (when policy is `Reject`) |
| `MaxDepthExceeded` | Maximum nesting depth exceeded |
| `MaxStringLengthExceeded` | Maximum string length exceeded |
| `MaxArrayLengthExceeded` | Maximum array length exceeded |
| `MaxObjectLengthExceeded` | Maximum object length exceeded |
| `MaxNodeCountExceeded` | Maximum node count exceeded |

## `JsonErrorPosition`

Human-readable (line/column) position of an error.

```
pub struct JsonErrorPosition {
    pub line: usize,
    pub column: usize,
}
```

## `JsonError`

JSON error containing the kind and the byte offset.

```
pub struct JsonError {
    pub kind: JsonErrorKind,
    pub offset: usize,
}
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(kind, offset) -> Self` | `pub(crate)` constructor |
| `fn line_column(&self, input: &[u8]) -> JsonErrorPosition` | Converts byte offset to line/column position |
