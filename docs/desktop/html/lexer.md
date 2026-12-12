# HTML — Lexer

[Rust source](../../../src/desktop/html/lexer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `html` Cargo feature in the standard profile. This cursor belongs to the format implementation and is not a stable entry point. Start with the public parser for application code.

## `Cursor<'a>`

Low-level byte cursor for traversing HTML input.

```
pub(crate) struct Cursor<'a>
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Creates a cursor positioned at the start |
| `const fn position(&self) -> usize` | Returns the current byte offset |
| `fn remaining(&self) -> &'a [u8]` | Returns the remaining byte slice from current position |
| `fn starts_with(&self, prefix: &[u8]) -> bool` | Checks if remaining bytes start with a prefix |
| `fn read_while<F>(&mut self, pred: F) -> &'a str` | Reads bytes while predicate holds, returns as `&str` |
| `fn read_tag_name(&mut self) -> &'a str` | Reads an HTML tag name (alphanumeric + `-`) |
| `fn peek(&self) -> Option<u8>` | Returns the current byte without advancing |
| `fn advance(&mut self, n: usize)` | Advances by `n` bytes |
| `fn next(&mut self) -> Option<u8>` | Returns the current byte and advances by 1 |
