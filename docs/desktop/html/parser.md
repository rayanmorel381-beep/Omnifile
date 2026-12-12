# HTML — Parser

[Rust source](../../../src/desktop/html/parser.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `html` Cargo feature in the standard profile. Use byte input and configurable parser limits. Validation and owned-tree conversion are separate operations where indicated.

## Constants

| Name | Description |
|---|---|
| `VOID_ELEMENTS` | Built-in list of self-closing elements such as `br`, `img`, and `meta` |
| `RAW_TEXT_ELEMENTS` | Elements whose contents are treated as raw text: `script`, `style` |
| `DEFAULT_MAX_HTML_DEPTH` | Default nesting depth limit (`128`) |

## `HtmlLimits`

```rust
pub struct HtmlLimits {
    pub max_depth: usize,
    pub max_node_count: usize,
    pub max_attribute_count: usize,
    pub max_attribute_value_len: usize,
}
```

### Defaults (`DEFAULT_HTML_LIMITS`)

| Field | Value |
|---|---|
| `max_depth` | 128 |
| `max_node_count` | 262 144 (256K) |
| `max_attribute_count` | 256 |
| `max_attribute_value_len` | 65 536 (64 KB) |

## `HtmlParser<'a>`

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Create the parser |
| `const fn limits(self, limits: HtmlLimits) -> Self` | Override the full limit set |
| `const fn max_depth(self, depth: usize) -> Self` | Override only the depth limit |
| `fn parse(self) -> Result<HtmlValue<'a>, HtmlError>` | Parse the document |
| `fn validate(self) -> Result<(), HtmlError>` | Validate without returning the tree |

## Recommended custom configuration

```rust
let doc = HtmlParser::new(bytes)
    .max_depth(32)
    .parse()?;
```

or

```rust
let doc = HtmlLimits { max_depth: 32, ..DEFAULT_HTML_LIMITS }.parse(bytes)?;
```

## Public functions

| Function | Description |
|---|---|
| `parse_html(bytes)` | Parse with default limits |
| `validate_html(bytes)` | Fast validation only |
| `validate_html_file(path)` | Validate a file from disk |
| `html_node_tags(input)` | Extract tag names from the document |
| `strict_validate_html(bytes)` | Stronger checks for duplicate attributes, malformed comments, and invalid entities |


HTML validation is structural, not a browser DOM or CSS engine.

Use `parse_html_with_limits(bytes, limits)` for a one-off limit override. Use `parse_html_with_max_depth(bytes, depth)` for a depth-only override.
