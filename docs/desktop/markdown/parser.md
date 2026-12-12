# Markdown — Parser

[Rust source](../../../src/desktop/markdown/parser.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `markdown` Cargo feature in the standard profile. Use byte input and configurable parser limits. Validation and owned-tree conversion are separate operations where indicated.

## `MdLimits`

```rust
pub struct MdLimits {
    pub max_depth: usize,
    pub max_line_len: usize,
    pub max_list_len: usize,
    pub max_node_count: usize,
}
```

### Defaults (`DEFAULT_MD_LIMITS`)

| Field | Value |
|---|---|
| `max_depth` | 64 |
| `max_line_len` | 65 536 (64 KB) |
| `max_list_len` | 16 384 |
| `max_node_count` | 131 072 (128K) |

## `MdParser<'a>`

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Create the parser |
| `const fn limits(self, limits: MdLimits) -> Self` | Override the full limit set |
| `const fn max_depth(self, depth: usize) -> Self` | Override only the nesting limit |
| `fn parse(self) -> Result<MdNode, MdError>` | Parse to `MdNode::Document` |
| `fn validate(self) -> Result<(), MdError>` | Validate without keeping the tree |

## Block parsing order

The parser processes lines in this order:

1. blank lines
2. thematic breaks
3. headings
4. fenced code blocks
5. block quotes
6. lists
7. tables
8. paragraphs

## Recommended custom configuration

```rust
let doc = MdParser::new(bytes)
    .max_depth(16)
    .parse()?;
```

or

```rust
let doc = MdLimits { max_depth: 16, ..DEFAULT_MD_LIMITS }.parse(bytes)?;
```

## Public functions

| Function | Description |
|---|---|
| `parse_md(bytes)` | Parse with default limits |
| `validate_md(bytes)` | Fast validation only |
| `parse_md_file(path)` | Parse a file from disk |
| `strict_validate_md(bytes)` | Stronger checks for empty documents, malformed headings, and inconsistent table/list structure |


The parser returns a native MdNode tree. Markdown-to-PDF uses that tree, not flattened text.

Use `parse_md_with_limits(bytes, limits)` for a one-off limit override. Use `parse_md_with_max_depth(bytes, depth)` for a depth-only override.
