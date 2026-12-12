# Markdown — Lexer

[Rust source](../../../src/desktop/markdown/lexer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `markdown` Cargo feature in the standard profile. This cursor belongs to the format implementation and is not a stable entry point. Start with the public parser for application code.

## `MdLine<'a>`

Represents a single line of Markdown input with indentation tracking.

```
#[derive(Clone, Copy)]
pub struct MdLine<'a> {
    pub content: &'a str,
    pub offset: usize,
    pub indent: usize,
}
```

## `LineCursor<'a>`

Line-based scanner for Markdown input with peek/advance semantics.

```
pub struct LineCursor<'a>
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Creates a cursor positioned at the start |
| `const fn position(&self) -> usize` | Returns the current byte offset |
| `fn peek_line(&self) -> Result<Option<MdLine<'a>>, MdError>` | Returns the current line without consuming it |
| `fn advance_line(&mut self)` | Advances past the current line |

### Design

Unlike the INI `LineCursor` which auto-skips blanks, the Markdown cursor exposes every line (including blank ones) to the parser, which handles blank-line semantics itself.

## Internal helper

| Function | Description |
|---|---|
| `find_line_end(bytes, start) -> usize` | Finds the next `\n` or end of input |
