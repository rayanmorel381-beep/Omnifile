# JSON — String

[Rust source](../../../src/desktop/json/string.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `json` Cargo feature in the standard profile. This file describes one step of the format parser; use the public parser for a complete document.

## `ParsedString<'a>`

Represents a parsed JSON string, tracking its raw position in the input.

```
pub(crate) struct ParsedString<'a> {
    pub raw: &'a str,
    pub start: usize,
    pub end: usize,
}
```

## `parse_string`

Parses a JSON string (consuming the opening and closing `"`).

```
pub(crate) fn parse_string(cursor: &mut Cursor<'_>) -> Result<ParsedString<'_>, JsonError>
```

### Escape handling

| Sequence | Output |
|---|---|
| `\"` | `"` |
| `\\` | `\` |
| `\/` | `/` |
| `\b` | backspace |
| `\f` | form feed |
| `\n` | newline |
| `\r` | carriage return |
| `\t` | tab |
| `\uXXXX` | Unicode code point |

### Unicode support

- Handles `\uXXXX` hex escapes via `parse_u16_hex`
- Full surrogate pair support: a high surrogate (`0xD800..0xDBFF`) must be followed by `\u` + low surrogate (`0xDC00..0xDFFF`)
- Validates UTF-8 segments between escapes via `validate_utf8_segment`
