# XML — Parser

[Rust source](../../../src/desktop/xml/parser.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `xml` Cargo feature in the standard profile. Use byte input and configurable parser limits. Validation and owned-tree conversion are separate operations where indicated.

## `XmlLimits`

```rust
pub struct XmlLimits {
    pub max_depth: usize,
    pub max_node_count: usize,
    pub max_attribute_count: usize,
    pub max_attribute_value_len: usize,
}
```

### Defaults (`DEFAULT_XML_LIMITS`)

| Field | Value |
|---|---|
| `max_depth` | 128 |
| `max_node_count` | 262 144 (256K) |
| `max_attribute_count` | 256 |
| `max_attribute_value_len` | 65 536 (64 KB) |

## `XmlParser<'a>`

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Create the parser |
| `const fn limits(self, limits: XmlLimits) -> Self` | Override the default limits |
| `const fn max_depth(self, depth: usize) -> Self` | Override only the nesting depth |
| `fn parse(self) -> Result<XmlValue<'a>, XmlError>` | Parse the document |
| `fn validate(self) -> Result<(), XmlError>` | Validate only |

## Recommended custom configuration

```rust
let doc = XmlParser::new(bytes)
    .max_depth(32)
    .parse()?;
```

or

```rust
let doc = XmlLimits { max_depth: 32, ..DEFAULT_XML_LIMITS }.parse(bytes)?;
```

## Public functions

| Function | Description |
|---|---|
| `parse_xml(bytes)` | Parse with default limits |
| `validate_xml(bytes)` | Fast validation |
| `validate_xml_file(path)` | Validate from a file |
| `xml_node_tags(input)` | Extract tag names from the document |
| `strict_validate_xml(bytes)` | Stronger checks for duplicate attributes, malformed entities, declaration issues, and root validity |
