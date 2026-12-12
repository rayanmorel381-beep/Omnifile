# PDF — Value

[Rust source](../../../src/desktop/pdf/value.rs) · [Feature profiles](../../FEATURES.md)

This implementation is available only with explicit `pdf` activation, not through default or `full`. Native values and the core conversion model are different types.

## `PdfValue`

Value representing a parsed PDF document.

```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdfValue {
    Document {
        version: (u8, u8),
        page_count: usize,
    },
}
```

### Variants

| Variant | Fields | Description |
|---|---|---|
| `Document` | `version: (u8, u8)`, `page_count: usize` | A parsed PDF document with its version and page count |

### Methods

| Signature | Description |
|---|---|
| `fn is_document(&self) -> bool` | `true` if `Document` |
| `fn version(&self) -> (u8, u8)` | Returns the PDF version as `(major, minor)` |
| `fn page_count(&self) -> usize` | Returns the number of pages |
