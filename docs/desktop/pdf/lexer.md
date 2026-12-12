# PDF — Lexer

[Rust source](../../../src/desktop/pdf/parser/lexer.rs) · [Feature profiles](../../FEATURES.md)

This implementation is available only with explicit `pdf` activation, not through default or `full`. This cursor belongs to the format implementation and is not a stable entry point. Start with the public parser for application code.

## `Cursor<'a>`

Low-level byte cursor for traversing PDF input.

```
pub struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Creates a cursor positioned at the start |
| `const fn position(&self) -> usize` | Returns the current byte offset |
| `const fn bytes(&self) -> &'a [u8]` | Returns the full byte slice |
| `const fn is_eof(&self) -> bool` | `true` if the cursor has reached the end |
| `fn peek(&self) -> Option<u8>` | Returns the current byte without advancing |
| `fn advance(&mut self, n: usize)` | Advances by `n` bytes (clamped to end) |
| `fn next(&mut self) -> Option<u8>` | Returns the current byte and advances by 1 |
| `fn skip_whitespace(&mut self)` | Skips whitespace (`  `, `\t`, `\n`, `\r`, `0x00`, `0x0C`) and `%` comments |
| `fn starts_with(&self, prefix: &[u8]) -> bool` | Checks if remaining bytes start with a prefix |
