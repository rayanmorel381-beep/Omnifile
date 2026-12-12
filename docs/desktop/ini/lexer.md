# INI — Lexer

[Rust source](../../../src/desktop/ini/lexer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `ini` Cargo feature in the standard profile. This cursor belongs to the format implementation and is not a stable entry point. Start with the public parser for application code.

## `IniLine<'a>`

Represents a single meaningful line of INI input.

```
pub struct IniLine<'a> {
    pub content: &'a str,
    pub offset: usize,
}
```

## `LineCursor<'a>`

Line-based scanner for INI input.

```
pub struct LineCursor<'a>
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Creates a cursor positioned at the start |
| `const fn position(&self) -> usize` | Returns the current byte offset |
| `fn next_line(&mut self) -> Result<Option<IniLine<'a>>, IniError>` | Returns the next non-blank, non-comment line |

### Line filtering

- Blank lines are skipped
- Comment lines starting with `;` or `#` are skipped
- Trailing whitespace (`\r`, spaces, tabs) is trimmed from each line
- Leading whitespace is trimmed from content
- Returns `IniErrorKind::InvalidUtf8` if a line is not valid UTF-8

## Internal helpers

| Function | Description |
|---|---|
| `find_line_end(bytes, start) -> usize` | Finds the next `\n` or end of input |
| `trim_ascii_end(bytes) -> &[u8]` | Trims trailing spaces, `\r`, and tabs |
