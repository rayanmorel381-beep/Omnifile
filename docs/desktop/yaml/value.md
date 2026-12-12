# YAML — Value

[Rust source](../../../src/desktop/yaml/value.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `yaml` Cargo feature in the standard profile. Native values and the core conversion model are different types.

## `YamlValue`

The native parser returns scalar values or Sequence/Mapping markers. Use [omnifile::api::parse_yaml_document](document.md) for the owned tree.

~~~rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum YamlValue<'a> {
    Null,
    Bool(bool),
    Number(f64),
    String(&'a str),
    Sequence,
    Mapping,
}
~~~

### Accessors

- `pub const fn is_mapping(&self) -> bool`
- `pub const fn is_sequence(&self) -> bool`
- `pub const fn as_str(&self) -> Option<&str>`
- `pub const fn as_bool(&self) -> Option<bool>`
- `pub const fn as_number(&self) -> Option<f64>`
