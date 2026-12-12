# JSON — Value

[Rust source](../../../src/desktop/json/value.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `json` Cargo feature in the standard profile. Native values and the core conversion model are different types.

## `JsonValue`

The zero-copy parser returns scalar values or Array/Object markers. For a full owned tree or exact numeric spelling, use [json::document](document.md).

~~~rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JsonValue<'a> {
    Null,
    Bool(bool),
    Number(f64),
    String(&'a str),
    Array,
    Object,
}
~~~

### Accessors

- `pub const fn is_object(&self) -> bool`
- `pub const fn is_array(&self) -> bool`
- `pub const fn as_str(&self) -> Option<&str>`
- `pub const fn as_bool(&self) -> Option<bool>`
- `pub const fn as_number(&self) -> Option<f64>`
