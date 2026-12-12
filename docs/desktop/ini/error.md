# INI — Error

[Rust source](../../../src/desktop/ini/error.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `ini` Cargo feature in the standard profile. Use the error kind and byte offset for diagnostics; the format-specific error can be adapted by the core facade.

## `IniErrorKind`

Enumeration of INI error types.

```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IniErrorKind
```

### Variants

| Variant | Description |
|---|---|
| `InvalidUtf8` | Invalid UTF-8 sequence |
| `UnterminatedSection` | Unclosed `[section]` bracket |
| `EmptySectionName` | Empty section name `[]` |
| `InvalidKey` | Missing `=` separator or empty key |
| `DuplicateSection` | Duplicate section name (strict mode) |
| `DuplicateKey` | Duplicate key within a section (strict mode) |
| `MaxSectionsExceeded` | Maximum section count exceeded |
| `MaxKeysExceeded` | Maximum keys per section exceeded |
| `MaxKeyLengthExceeded` | Maximum key length exceeded |
| `MaxValueLengthExceeded` | Maximum value length exceeded |
| `IoError` | I/O error |

## `IniErrorPosition`

Human-readable (line/column) position of an error.

```
pub struct IniErrorPosition {
    pub line: usize,
    pub column: usize,
}
```

## `IniError`

INI error containing the kind and the byte offset.

```
pub struct IniError {
    pub kind: IniErrorKind,
    pub offset: usize,
}
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(kind, offset) -> Self` | `pub(crate)` constructor |
| `fn line_column(&self, input: &[u8]) -> IniErrorPosition` | Converts byte offset to line/column position |
