# Markdown — Error

[Rust source](../../../src/desktop/markdown/error.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `markdown` Cargo feature in the standard profile. Use the error kind and byte offset for diagnostics; the format-specific error can be adapted by the core facade.

## `MdErrorKind`

Enumeration of Markdown error types.

```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MdErrorKind
```

### Variants

| Variant | Description |
|---|---|
| `Eof` | Unexpected end of file / empty document |
| `InvalidHeading` | Malformed ATX heading (level > 6 or missing space) |
| `UnterminatedCodeBlock` | Unclosed fenced code block |
| `UnterminatedCodeSpan` | Unclosed inline code span |
| `MaxDepthExceeded` | Maximum nesting depth exceeded |
| `MaxLineLengthExceeded` | Maximum line length exceeded |
| `MaxNodeCountExceeded` | Maximum node count exceeded |
| `MaxListLengthExceeded` | Maximum list length exceeded |
| `InvalidUtf8` | Invalid UTF-8 sequence |
| `IoError` | I/O error |

## `MdErrorPosition`

Human-readable (line/column) position of an error.

```
pub struct MdErrorPosition {
    pub line: usize,
    pub column: usize,
}
```

## `MdError`

Markdown error containing the kind and the byte offset.

```
pub struct MdError {
    pub kind: MdErrorKind,
    pub offset: usize,
}
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(kind, offset) -> Self` | `pub(crate)` constructor |
| `fn line_column(&self, input: &[u8]) -> MdErrorPosition` | Converts byte offset to line/column position |
