# CSV — Error

[Rust source](../../../src/desktop/csv/error.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `csv` Cargo feature in the standard profile. Use the error kind and byte offset for diagnostics; the format-specific error can be adapted by the core facade.

## `CsvErrorKind`

Enumeration of CSV error types.

```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsvErrorKind
```

### Variants

| Variant | Description |
|---|---|
| `Eof` | Unexpected end of file |
| `InvalidUtf8` | Invalid UTF-8 sequence |
| `UnterminatedQuotedField` | Unclosed quoted field |
| `InvalidQuotedField` | Malformed quoted field |
| `MaxFieldLengthExceeded` | Maximum field length exceeded |
| `MaxColumnsExceeded` | Maximum column count exceeded |
| `MaxRowsExceeded` | Maximum row count exceeded |
| `MaxNodeCountExceeded` | Maximum node count exceeded |
| `IoError` | I/O error |

## `CsvErrorPosition`

Human-readable (line/column) position of an error.

```
pub struct CsvErrorPosition {
    pub line: usize,
    pub column: usize,
}
```

## `CsvError`

CSV error containing the kind and the byte offset.

```
pub struct CsvError {
    pub kind: CsvErrorKind,
    pub offset: usize,
}
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(kind, offset) -> Self` | `pub(crate)` constructor |
| `fn line_column(&self, input: &[u8]) -> CsvErrorPosition` | Converts byte offset to line/column position in the source text |
