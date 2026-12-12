# XML — Lexer

[Rust source](../../../src/desktop/xml/lexer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `xml` Cargo feature in the standard profile. This cursor belongs to the format implementation and is not a stable entry point. Start with the public parser for application code.

## `Cursor<'a>`

Low-level byte cursor for traversing XML input.

```
pub(crate) struct Cursor<'a>
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Creates a cursor positioned at the start |
| `const fn position(&self) -> usize` | Returns the current byte offset |
| `fn peek(&self) -> Option<u8>` | Returns the current byte without advancing |
| `fn peek_at(&self, n: usize) -> Option<u8>` | Returns the byte at offset `n` from current position |
| `fn advance(&mut self, n: usize)` | Advances by `n` bytes |
| `fn next(&mut self) -> Option<u8>` | Returns the current byte and advances by 1 |
| `fn skip_whitespace(&mut self)` | Skips whitespace characters |
| `fn starts_with(&self, prefix: &[u8]) -> bool` | Checks if remaining bytes start with a prefix |
| `fn read_name(&mut self) -> &'a str` | Reads an XML name (element or attribute) |
| `fn read_attr_value(&mut self) -> Result<&'a str, XmlError>` | Reads a quoted attribute value |
| `fn read_text_until_lt(&mut self) -> &'a str` | Reads text content up to `<` |
| `fn expect(&mut self, b: u8) -> Result<(), XmlError>` | Expects and consumes a specific byte |
| `fn expect_str(&mut self, s: &[u8]) -> Result<(), XmlError>` | Expects and consumes a byte sequence |
| `fn try_consume(&mut self, s: &[u8]) -> bool` | Consumes if matching, returns success |

## Helper functions

| Function | Description |
|---|---|
| `is_name_start(b: u8) -> bool` | Valid XML name start character (letter, `_`, `:`) |
| `is_name_char(b: u8) -> bool` | Valid XML name continuation character (letter, digit, `_`, `:`, `-`, `.`) |
