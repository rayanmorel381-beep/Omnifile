# JSON — Parser

[Rust source](../../../src/desktop/json/parser.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `json` Cargo feature in the standard profile. Use byte input and configurable parser limits. Validation and owned-tree conversion are separate operations where indicated.

## `DuplicateKeyPolicy`

Controls how duplicate object keys are handled.

```rust
pub enum DuplicateKeyPolicy {
    Allow,
    Reject,
}
```

## `JsonLimits`

Configurable limits for the JSON parser.

```rust
pub struct JsonLimits {
    pub max_depth: usize,
    pub max_string_len: usize,
    pub max_array_len: usize,
    pub max_object_len: usize,
    pub max_node_count: usize,
    pub duplicate_key_policy: DuplicateKeyPolicy,
}
```

### Defaults (`DEFAULT_JSON_LIMITS`)

| Field | Value |
|---|---|
| `max_depth` | 64 |
| `max_string_len` | 65 536 (64 KB) |
| `max_array_len` | 16 384 |
| `max_object_len` | 16 384 |
| `max_node_count` | 131 072 (128K) |
| `duplicate_key_policy` | `Allow` |

## `JsonParser<'a>`

```rust
pub struct JsonParser<'a>
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Create a parser with default limits |
| `const fn limits(self, limits: JsonLimits) -> Self` | Override all limits |
| `const fn max_depth(self, max_depth: usize) -> Self` | Override only the nesting depth |
| `fn parse(self) -> Result<JsonValue<'a>, JsonError>` | Parse a JSON value |
| `fn validate(self) -> Result<(), JsonError>` | Validate without returning the value tree |

## Recommended custom configuration

Use `parse_json(bytes)` for the default flow.
For advanced control, prefer:

```rust
let value = JsonParser::new(bytes)
    .limits(JsonLimits { duplicate_key_policy: DuplicateKeyPolicy::Reject, ..DEFAULT_JSON_LIMITS })
    .parse()?;
```

or

```rust
let value = JsonParser::new(bytes)
    .max_depth(16)
    .parse()?;
```

## Public functions

| Function | Description |
|---|---|
| `parse_json(bytes)` | Parse with default limits |
| `validate_json(bytes)` | Fast JSON validation |
| `validate_json_file(path)` | Validate from a file |
| `strict_validate_json(bytes)` | Validation with duplicate-key rejection |


JsonParser validates the document; JsonValue does not own all children. See [owned JSON documents](document.md).

Use `parse_json_with_limits(bytes, limits)` for a one-off limit override. Use `parse_json_with_max_depth(bytes, depth)` for a depth-only override.

## Shared grammar

Validation, the borrowed root view, owned documents and Omni use the same
lexer and structure parser. Document and strict validation compare decoded
keys, so an escaped spelling does not evade duplicate-key checks.
The ordinary Omni route retains the existing allow-duplicates policy.
The Omni number model preserves signed 64-bit integers exactly and rejects
integer literals outside that range instead of silently turning them into
floats. Decimal/exponent input is represented as finite IEEE 754 f64;
use the owned JSON document API for exact literal spelling or larger integers.
