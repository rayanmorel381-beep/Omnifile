# Markdown — Writer

[Rust source](../../../src/desktop/markdown/writer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `markdown` Cargo feature in the standard profile. This is a native writer helper. Use the core facade when converting across formats, and check the target format’s fidelity limits.

## `write_md`

Serializes an `MdNode` tree back into a Markdown string.

```
pub fn write_md(node: &MdNode) -> String
```

### Block rendering

| Node | Output |
|---|---|
| `Heading { level, text }` | `# text` (1–6 `#` characters) |
| `Paragraph { spans }` | Inline spans joined, terminated by `\n` |
| `CodeBlock { lang, content }` | Fenced with ` ``` ` (with optional language tag) |
| `BlockQuote { children }` | Each line prefixed with `> ` |
| `List { ordered, items }` | `- item` or `1. item` numbering |
| `ListItem { children }` | Inline spans (rendered inline within list) |
| `ThematicBreak` | `---\n` |
| `Table { headers, rows }` | Pipe-delimited table with `---` separator row |

### Inline rendering

| Inline | Output |
|---|---|
| `Text(t)` | `t` |
| `Bold(t)` | `**t**` |
| `Italic(t)` | `*t*` |
| `Code(t)` | `` `t` `` |
| `Link { text, url }` | `[text](url)` |
| `Image { alt, url }` | `![alt](url)` |
| `Math(t)` | `\(t\)` |

### Table handling

- Pipe characters within cell content are escaped (`\|`)
- Backslashes are also escaped (`\\`)
- Separator row uses ` --- ` for each column

For an escaped HTML fragment, use `omnifile::api::render_md_html`.
Omni converts Markdown nodes before the HTML writer serializes the output. Markdown PDF export consumes the AST through omnifile::api::convert or omnifile::api::convert_with_pdf_images.
