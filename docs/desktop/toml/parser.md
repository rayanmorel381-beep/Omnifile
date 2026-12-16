# TOML — Parser

[Rust source](../../../src/desktop/toml/parser.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `toml` Cargo feature in the standard profile. Use byte input and configurable parser limits. Validation and owned-tree conversion are separate operations where indicated.

## `TomlLimits`

```rust
pub struct TomlLimits {
    pub max_depth: usize,
    pub max_key_len: usize,
    pub max_string_len: usize,
    pub max_array_len: usize,
    pub max_table_len: usize,
    pub max_node_count: usize,
}
```

### Defaults (`DEFAULT_TOML_LIMITS`)

| Field | Value |
|---|---|
| `max_depth` | 64 |
| `max_key_len` | 256 |
| `max_string_len` | 65 536 (64 KB) |
| `max_array_len` | 16 384 |
| `max_table_len` | 16 384 |
| `max_node_count` | 131 072 (128K) |

## `TomlParser<'a>`

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Create the parser |
| `const fn limits(self, limits: TomlLimits) -> Self` | Override the default limits |
| `fn parse(self) -> Result<TomlValue<'a>, TomlError>` | Parse a TOML document |
| `fn validate(self) -> Result<(), TomlError>` | Validate only |

## Recommended custom configuration

```rust
let doc = TomlLimits { max_depth: 8, ..DEFAULT_TOML_LIMITS }.parse(bytes)?;
```

or

```rust
let doc = TomlParser::new(bytes)
    .limits(TomlLimits { max_depth: 8, ..DEFAULT_TOML_LIMITS })
    .parse()?;
```

## Public functions

| Function | Description |
|---|---|
| `parse_toml(bytes)` | Parse with default limits |
| `validate_toml(bytes)` | Fast validation |
| `validate_toml_file(path)` | Validate from a file |
| `strict_validate_toml(bytes)` | Detect duplicate keys/tables and stricter date or inline-table issues |


A limit can be overridden without changing global defaults.

Use `parse_toml_with_limits(bytes, limits)` for a one-off limit override. Use `parse_toml_with_max_depth(bytes, depth)` for a depth-only override.

The Omni reader takes table names and value boundaries from the syntax
parser, not separate source lines. This preserves multiline arrays, including
comments between elements. Basic string Unicode escapes are validated and
decoded; malformed escapes and extra content on the same line are rejected.
