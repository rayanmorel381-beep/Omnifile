# HTML — Error

[Rust source](../../../src/desktop/html/error.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `html` Cargo feature in the standard profile. Use the error kind and byte offset for diagnostics; the format-specific error can be adapted by the core facade.

## `HtmlErrorKind`

Enumeration of HTML error types.

```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HtmlErrorKind
```

### Variants

| Variant | Description |
|---|---|
| `Eof` | Unexpected end of file |
| `InvalidUtf8` | Invalid UTF-8 sequence |
| `InvalidTag` | Malformed tag |
| `UnterminatedTag` | Unclosed tag |
| `UnterminatedComment` | Unclosed comment |
| `UnterminatedAttribute` | Unclosed attribute value |
| `UnterminatedDoctype` | Unclosed doctype |
| `UnterminatedEntity` | Unclosed entity reference |
| `MismatchedClosingTag` | Closing tag does not match the opening tag |
| `UnexpectedClosingTag` | Closing tag without corresponding open |
| `DuplicateAttribute` | Duplicate attribute on an element |
| `InvalidEntity` | Invalid named or numeric entity |
| `MaxDepthExceeded` | Maximum nesting depth exceeded |
| `MaxNodeCountExceeded` | Maximum node count exceeded |
| `MaxAttributeCountExceeded` | Maximum attribute count per element exceeded |
| `MaxAttributeValueLengthExceeded` | Maximum attribute value length exceeded |

## `HtmlErrorPosition`

Human-readable (line/column) position of an error.

```
pub struct HtmlErrorPosition {
    pub line: usize,
    pub column: usize,
}
```

## `HtmlError`

HTML error containing the kind and the byte offset.

```
pub struct HtmlError {
    pub kind: HtmlErrorKind,
    pub offset: usize,
}
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(kind, offset) -> Self` | `pub(crate)` constructor |
| `fn line_column(&self, input: &[u8]) -> HtmlErrorPosition` | Converts byte offset to line/column position |
