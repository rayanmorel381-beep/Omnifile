# YAML — Lexer

[Rust source](../../../src/desktop/yaml/lexer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `yaml` Cargo feature in the standard profile. This cursor belongs to the format implementation and is not a stable entry point. Start with the public parser for application code.

## `YamlLine<'a>`

Represents a single meaningful line of YAML input.

```
pub struct YamlLine<'a> {
    pub indent: usize,
    pub content: &'a str,
    pub offset: usize,
}
```

## `LineCursor<'a>`

Line-based scanner for YAML input. Operates line-by-line rather than byte-by-byte.

```
pub struct LineCursor<'a>
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Creates a cursor positioned at the start |
| `fn peek(&self) -> Result<Option<YamlLine<'a>>, YamlError>` | Returns the next non-blank line without consuming it |
| `fn next(&mut self) -> Result<Option<YamlLine<'a>>, YamlError>` | Returns and consumes the next non-blank line |

### Line filtering

- Blank lines are skipped automatically
- Comment lines (starting with `#` after optional whitespace) are skipped
- Document markers (`---`, `...`) at indent 0 are skipped
- Tab characters in indentation are rejected with `YamlErrorKind::TabIndentation`
