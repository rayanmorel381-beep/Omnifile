# TOML — Writer

[Rust source](../../../src/desktop/toml/writer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `toml` Cargo feature in the standard profile. This is a native writer helper. Use the core facade when converting across formats, and check the target format’s fidelity limits.

## `TomlNode<'a>`

Node tree for writing TOML output.

```
pub enum TomlNode<'a> {
    String(&'a str),
    Integer(i64),
    Float(f64),
    Bool(bool),
    Array(Vec<TomlNode<'a>>),
    Table(Vec<(&'a str, TomlNode<'a>)>),
}
```

## `write_toml`

Serializes a `TomlNode` tree into a TOML string.

```
pub fn write_toml(node: &TomlNode<'_>) -> String
```

### Behavior

- Top-level must be a `Table`
- Subtables are written with `[section]` headers via `write_header_path`
- Array-of-tables use `[[section]]` headers (detected by `is_array_of_tables`)
- Table entries are written by `write_table_entries` which recursively handles nested structure
- Keys are quoted by `write_key` when they contain non-bare characters
- Values are written by `write_value`:
  - Strings are always double-quoted
  - Arrays use `[item, item]` inline format
  - Nested tables are rendered as sections, not inline

The writer exposes helpers for escaped strings, numeric values and section declarations. Numeric helper input is validated before emission.
