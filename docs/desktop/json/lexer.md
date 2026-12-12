# JSON — Lexer

[Rust source](../../../src/desktop/json/lexer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `json` Cargo feature in the standard profile. This cursor belongs to the format implementation and is not a stable entry point. Start with the public parser for application code.

## `Cursor<'a>`

Low-level byte cursor for traversing JSON input. Visibility: `pub(crate)`.

```
pub(crate) struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Creates a cursor positioned at the start |
| `const fn position(&self) -> usize` | Returns the current byte offset |
| `const fn len(&self) -> usize` | Returns remaining bytes count |
| `const fn bytes(&self) -> &'a [u8]` | Returns the full byte slice |
| `fn peek(&self) -> Option<u8>` | Returns the current byte without advancing |
| `fn advance(&mut self, n: usize)` | Advances by `n` bytes (clamped to end) |
| `fn skip_ws(&mut self)` | Skips whitespace characters (` `, `\t`, `\n`, `\r`) |
| `fn consume(&mut self, expected: u8) -> Result<(), JsonError>` | Consumes an expected byte or errors |
| `fn try_consume(&mut self, expected: u8) -> bool` | Consumes if matching, returns success |
| `fn expect_bytes(&mut self, expected: &[u8]) -> Result<(), JsonError>` | Expects an exact byte sequence |
