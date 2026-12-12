# YAML — Error

[Rust source](../../../src/desktop/yaml/error.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `yaml` Cargo feature in the standard profile. Use the error kind and byte offset for diagnostics; the format-specific error can be adapted by the core facade.

## `YamlErrorKind`

Enumeration of YAML error types.

```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum YamlErrorKind
```

### Variants

| Variant | Description |
|---|---|
| `Eof` | Unexpected end of file |
| `InvalidUtf8` | Invalid UTF-8 sequence |
| `InvalidIndentation` | Inconsistent or tab-based indentation |
| `InvalidScalar` | Malformed scalar value |
| `UnsupportedFeature` | Unsupported YAML feature (anchors, aliases, tags, block scalars, flow collections) |
| `MaxDepthExceeded` | Maximum nesting depth exceeded |
| `MaxScalarLengthExceeded` | Maximum scalar length exceeded |
| `MaxSequenceLengthExceeded` | Maximum sequence length exceeded |
| `MaxMappingLengthExceeded` | Maximum mapping length exceeded |
| `MaxNodeCountExceeded` | Maximum node count exceeded |
| `TabIndentation` | Tab character used for indentation |
| `IoError` | I/O error |

## `YamlErrorPosition`

Human-readable (line/column) position of an error.

```
pub struct YamlErrorPosition {
    pub line: usize,
    pub column: usize,
}
```

## `YamlError`

YAML error containing the kind and the byte offset.

```
pub struct YamlError {
    pub kind: YamlErrorKind,
    pub offset: usize,
}
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(kind, offset) -> Self` | `pub(crate)` constructor |
| `fn line_column(&self, input: &[u8]) -> YamlErrorPosition` | Converts byte offset to line/column position |
