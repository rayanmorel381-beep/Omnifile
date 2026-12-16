# INI — Parser

[Rust source](../../../src/desktop/ini/parser.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `ini` Cargo feature in the standard profile. Use byte input and configurable parser limits. Validation and owned-tree conversion are separate operations where indicated.

## `IniLimits`

```rust
pub struct IniLimits {
    pub max_sections: usize,
    pub max_keys_per_section: usize,
    pub max_key_len: usize,
    pub max_value_len: usize,
}
```

### Defaults (`DEFAULT_INI_LIMITS`)

| Field | Value |
|---|---|
| `max_sections` | 1 024 |
| `max_keys_per_section` | 4 096 |
| `max_key_len` | 256 |
| `max_value_len` | 65 536 (64 KB) |

## `IniParser<'a>`

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Create the parser |
| `const fn limits(self, limits: IniLimits) -> Self` | Override the default limit set |
| `fn position(&self) -> usize` | Current byte position |
| `fn parse(self) -> Result<Vec<IniValue<'a>>, IniError>` | Parse the document into a flat list of sections and entries |
| `fn validate(self) -> Result<(), IniError>` | Validate only |

## Recommended custom configuration

```rust
let values = IniParser::new(bytes)
    .limits(IniLimits { max_sections: 8, ..DEFAULT_INI_LIMITS })
    .parse()?;
```

or

```rust
let values = IniParser::new(bytes)
    .limits(IniLimits { max_sections: 8, ..DEFAULT_INI_LIMITS })
    .parse()?;
```

## Public functions

| Function | Description |
|---|---|
| `parse_ini(bytes)` | Parse with default limits |
| `validate_ini(bytes)` | Fast validation |
| `validate_ini_file(path)` | Validate from a file |
| `strict_validate_ini(bytes)` | Detect duplicate sections and duplicate keys within the same section |

Native parsing, validation and Omni conversion share one line scan.
Strict validation reports duplicate sections and keys at the offending line.
