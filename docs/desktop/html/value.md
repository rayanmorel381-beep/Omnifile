# HTML — Value

[Rust source](../../../src/desktop/html/value.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `html` Cargo feature in the standard profile. Native values and the core conversion model are different types.

## `HtmlValue`

A lightweight parsed node category. Document, Element, Comment and Doctype are markers. For structured conversion use the core value model; serialization uses HtmlNode.

~~~rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HtmlValue<'a> {
    Document,
    Element,
    Text(&'a str),
    Comment,
    Doctype,
}
~~~

### Accessors

- `pub const fn is_document(&self) -> bool`
- `pub const fn is_element(&self) -> bool`
- `pub const fn is_comment(&self) -> bool`
- `pub const fn is_doctype(&self) -> bool`
- `pub const fn as_text(&self) -> Option<&str>`
