# INI — Value

[Rust source](../../../src/desktop/ini/value.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `ini` Cargo feature in the standard profile. Native values and the core conversion model are different types.

## `IniValue`

The native INI parser returns a flat ordered sequence of Section and Entry records. Field text borrows from the input. The core facade maps these records into sections and keys.

~~~rust
pub enum IniValue<'a> {
    Section(&'a str),
    Entry {
        key: &'a str,
        value: &'a str,
    },
}
~~~

### Accessors

- `pub const fn as_section(&self) -> Option<&str>`
- `pub const fn as_entry(&self) -> Option<(&str, &str)>`
- `pub const fn is_section(&self) -> bool`
- `pub const fn is_entry(&self) -> bool`
