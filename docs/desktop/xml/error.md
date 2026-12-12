# XML — Error

[Rust source](../../../src/desktop/xml/error.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `xml` Cargo feature in the standard profile. Use the error kind and byte offset for diagnostics; the format-specific error can be adapted by the core facade.

## `XmlErrorKind`

Enumeration of XML error types.

```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XmlErrorKind
```

### Variants

| Variant | Description |
|---|---|
| `Eof` | Unexpected end of file |
| `InvalidUtf8` | Invalid UTF-8 sequence |
| `InvalidTag` | Malformed tag |
| `InvalidName` | Invalid element or attribute name |
| `InvalidAttribute` | Malformed attribute |
| `UnterminatedTag` | Unclosed tag |
| `UnterminatedComment` | Unclosed comment |
| `UnterminatedCdata` | Unclosed CDATA section |
| `UnterminatedString` | Unclosed string literal |
| `UnterminatedProcessingInstruction` | Unclosed processing instruction |
| `MismatchedClosingTag` | Closing tag does not match the opening tag |
| `UnexpectedClosingTag` | Closing tag without corresponding open |
| `DuplicateAttribute` | Duplicate attribute on an element |
| `InvalidEntity` | Invalid entity reference |
| `MaxDepthExceeded` | Maximum nesting depth exceeded |
| `MaxNodeCountExceeded` | Maximum node count exceeded |
| `MaxAttributeCountExceeded` | Maximum attribute count per element exceeded |
| `MaxAttributeValueLengthExceeded` | Maximum attribute value length exceeded |

## `XmlErrorPosition`

Human-readable (line/column) position of an error.

```
pub struct XmlErrorPosition {
    pub line: usize,
    pub column: usize,
}
```

## `XmlError`

XML error containing the kind and the byte offset.

```
pub struct XmlError {
    pub kind: XmlErrorKind,
    pub offset: usize,
}
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(kind, offset) -> Self` | `pub(crate)` constructor |
| `fn line_column(&self, input: &[u8]) -> XmlErrorPosition` | Converts byte offset to line/column position |
