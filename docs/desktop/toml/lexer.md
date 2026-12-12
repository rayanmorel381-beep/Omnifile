# TOML — Lexer

[Rust source](../../../src/desktop/toml/lexer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `toml` Cargo feature in the standard profile. This cursor belongs to the format implementation and is not a stable entry point. Start with the public parser for application code.

## `Cursor<'a>`

Low-level byte cursor for traversing TOML input.

```
pub(crate) struct Cursor<'a>
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Creates a cursor positioned at the start |
| `const fn position(&self) -> usize` | Returns the current byte offset |
| `fn peek(&self) -> Option<u8>` | Returns the current byte without advancing |
| `fn advance(&mut self, n: usize)` | Advances by `n` bytes |
| `fn next(&mut self) -> Option<u8>` | Returns the current byte and advances by 1 |
| `fn skip_whitespace_inline(&mut self)` | Skips spaces and tabs (not newlines) |
| `fn skip_whitespace_and_newlines(&mut self)` | Skips all whitespace including newlines |
| `fn skip_comment_and_newline(&mut self)` | Skips a `#` comment through end of line |
| `fn read_bare_key(&mut self) -> &'a str` | Reads a bare key (`[A-Za-z0-9_-]+`) |
| `fn read_basic_string(&mut self) -> Result<&'a str, TomlError>` | Reads a `"`-delimited basic string with escape support |
| `fn read_literal_string(&mut self) -> Result<&'a str, TomlError>` | Reads a `'`-delimited literal string (no escapes) |
| `fn read_string(&mut self) -> Result<&'a str, TomlError>` | Reads either basic or literal string |
| `fn read_key(&mut self) -> Result<&'a str, TomlError>` | Reads a key (bare or quoted) |
| `fn read_number_or_date_raw(&mut self) -> &'a str` | Reads a raw number/date token |
