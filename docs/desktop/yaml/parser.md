# YAML — Parser

[Rust source](../../../src/desktop/yaml/parser.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `yaml` Cargo feature in the standard profile. Use byte input and configurable parser limits. Validation and owned-tree conversion are separate operations where indicated.

## `YamlLimits`

```rust
pub struct YamlLimits {
    pub max_depth: usize,
    pub max_scalar_len: usize,
    pub max_sequence_len: usize,
    pub max_mapping_len: usize,
    pub max_node_count: usize,
}
```

### Defaults (`DEFAULT_YAML_LIMITS`)

| Field | Value |
|---|---|
| `max_depth` | 64 |
| `max_scalar_len` | 65 536 (64 KB) |
| `max_sequence_len` | 16 384 |
| `max_mapping_len` | 16 384 |
| `max_node_count` | 131 072 (128K) |

## `YamlParser<'a>`

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Create the parser |
| `const fn limits(self, limits: YamlLimits) -> Self` | Override the full limit set |
| `const fn max_depth(self, depth: usize) -> Self` | Override only the depth limit |
| `fn parse(self) -> Result<YamlValue<'a>, YamlError>` | Parse a YAML value |
| `fn validate(self) -> Result<(), YamlError>` | Validate only |

## Recommended custom configuration

```rust
let value = YamlParser::new(bytes)
    .max_depth(16)
    .parse()?;
```

or

```rust
let value = YamlLimits { max_depth: 16, ..DEFAULT_YAML_LIMITS }.parse(bytes)?;
```

## Public functions

| Function | Description |
|---|---|
| `parse_yaml(bytes)` | Parse with default limits |
| `validate_yaml(bytes)` | Fast validation |
| `validate_yaml_file(path)` | Validate from a file |
| `strict_validate_yaml(bytes)` | Stronger checks for duplicate keys and invalid indentation patterns |


Use [the owned document parser](document.md) when you need nested value access.

Use `parse_yaml_with_limits(bytes, limits)` for a one-off limit override. Use `parse_yaml_with_max_depth(bytes, depth)` for a depth-only override.

Native parsing and validation require the whole input to be consumed.
The Omni reader uses the same mapping separator rules, including escaped
quotes inside keys, and rejects leftovers instead of returning a partial tree.
