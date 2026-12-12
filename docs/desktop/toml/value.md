# TOML — Value

[Rust source](../../../src/desktop/toml/value.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `toml` Cargo feature in the standard profile. Native values and the core conversion model are different types.

## `TomlValue`

The native parser returns scalar values or container markers. For an owned mapping and nested arrays, use the core facade. The native writer has its own TomlNode type.

~~~rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TomlValue<'a> {
    String(&'a str),
    Integer(i64),
    Float(f64),
    Bool(bool),
    Array,
    Table,
    InlineTable,
}
~~~

### Accessors

- `pub const fn as_str(&self) -> Option<&str>`
- `pub const fn as_integer(&self) -> Option<i64>`
- `pub const fn as_float(&self) -> Option<f64>`
- `pub const fn as_bool(&self) -> Option<bool>`
- `pub const fn is_array(&self) -> bool`
- `pub const fn is_table(&self) -> bool`
