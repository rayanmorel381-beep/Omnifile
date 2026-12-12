# PDF — Error

[Rust source](../../../src/desktop/pdf/error.rs) · [Feature profiles](../../FEATURES.md)

This implementation is available only with explicit `pdf` activation, not through default or `full`. Use the error kind and byte offset for diagnostics; the format-specific error can be adapted by the core facade.

## `PdfErrorKind`

Enumeration of PDF error types.

```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfErrorKind
```

### Variants

| Variant | Description |
|---|---|
| `InvalidHeader` | Missing or malformed `%PDF-X.Y` header |
| `InvalidObject` | Malformed or missing object in the body |
| `UnterminatedString` | Unclosed string literal |
| `UnterminatedArray` | Unclosed array |
| `UnterminatedDictionary` | Unclosed dictionary |
| `InvalidHexString` | Malformed hex string |
| `MissingStartxref` | Missing `startxref` keyword |
| `MaxObjectsExceeded` | Maximum object count exceeded |
| `IoError` | I/O error |

## `PdfErrorPosition`

Human-readable (line/column) position of an error.

```
pub struct PdfErrorPosition {
    pub line: usize,
    pub column: usize,
}
```

## `PdfError`

PDF error containing the kind and the byte offset.

```
pub struct PdfError {
    pub kind: PdfErrorKind,
    pub offset: usize,
}
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(kind, offset) -> Self` | `pub(crate)` constructor |
| `fn line_column(&self, input: &[u8]) -> PdfErrorPosition` | Converts byte offset to line/column position |
