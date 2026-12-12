# XML — Value

[Rust source](../../../src/desktop/xml/value.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `xml` Cargo feature in the standard profile. Native values and the core conversion model are different types.

## `XmlValue`

The lightweight XML value reports a node kind. Text and Cdata borrow from the input. Document and Element are markers, not an owned XML tree. The writer uses XmlNode.

~~~rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum XmlValue<'a> {
    Document,
    Element,
    Text(&'a str),
    Comment,
    Cdata(&'a str),
    ProcessingInstruction,
}
~~~

### Accessors

- `pub const fn is_document(&self) -> bool`
- `pub const fn is_element(&self) -> bool`
- `pub const fn is_comment(&self) -> bool`
- `pub const fn as_text(&self) -> Option<&str>`
- `pub const fn as_cdata(&self) -> Option<&str>`
