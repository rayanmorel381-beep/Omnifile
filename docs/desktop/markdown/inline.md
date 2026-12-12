# Markdown — Inline

[Rust source](../../../src/desktop/markdown/inline.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `markdown` Cargo feature in the standard profile. This file describes one step of the format parser; use the public parser for a complete document.

## `MdInline`

Inline element types for Markdown content.

```
#[derive(Debug, Clone, PartialEq)]
pub enum MdInline {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Link { text: String, url: String },
    Image { alt: String, url: String },
    Math(String),
}
```

### Variants

| Variant | Payload | Description |
|---|---|---|
| `Text` | `String` | Plain text |
| `Bold` | `String` | `**bold**` or `__bold__` |
| `Italic` | `String` | `*italic*` or `_italic_` |
| `Code` | `` String `` | `` `code` `` inline code span |
| `Link` | `text, url` | `[text](url)` |
| `Image` | `alt, url` | `![alt](url)` |
| `Math` | `String` | `$(math)` or `\(math\)` inline math |

## `parse_inline`

Parses inline Markdown elements from a text string.

```
pub fn parse_inline(text: &str, base_offset: usize) -> Result<Vec<MdInline>, MdError>
```

### Supported syntax

- Escape sequences: `\*`, `\[`, etc.
- Code spans: single or multiple backticks with matching close
- Bold: `**text**` or `__text__`
- Italic: `*text*` or `_text_`
- Math: `$(expr)` or `\(expr\)`
- Images: `![alt](url)`
- Linked images: `[![alt](image)](link)` are retained as image spans so the PDF exporter can resolve them.
- Links: `[text](url)`
- Autolinks: `<https://...>`

## `validate_inline`

Validates inline content without returning the parsed result.

```
pub fn validate_inline(text: &str, base_offset: usize) -> Result<(), MdError>
```
