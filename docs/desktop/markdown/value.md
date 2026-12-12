# Markdown — Value

[Rust source](../../../src/desktop/markdown/value.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `markdown` Cargo feature in the standard profile. Native values and the core conversion model are different types.

## `MdMeta`

Metadata extracted from Markdown documents.

```
#[derive(Debug, Clone, PartialEq)]
pub struct MdMeta {
    pub domains: Option<String>,
    pub elements: Option<String>,
    pub variables: Option<String>,
    pub extra: Vec<(String, String)>,
}
```

Extracted from paragraphs containing **Bold** keys followed by text values. Recognized keys: `domains`, `elements`, `variables`/`systems`. All other bold keys go into `extra`.

## `MdNode`

Node tree representing a parsed Markdown document.

```
#[derive(Debug, Clone, PartialEq)]
pub enum MdNode {
    Document { children: Vec<MdNode> },
    Heading { level: u8, text: String },
    Paragraph { spans: Vec<MdInline> },
    List { ordered: bool, items: Vec<MdNode> },
    ListItem { children: Vec<MdInline> },
    CodeBlock { lang: Option<String>, content: String },
    ThematicBreak,
    BlockQuote { children: Vec<MdNode> },
    Table { headers: Vec<String>, rows: Vec<Vec<String>> },
}
```

### Variants

| Variant | Description |
|---|---|
| `Document` | Root node containing child blocks |
| `Heading` | ATX heading with level (1–6) and text |
| `Paragraph` | Paragraph of inline spans |
| `List` | Ordered or unordered list |
| `ListItem` | Single list item with inline children |
| `CodeBlock` | Fenced code block with optional language |
| `ThematicBreak` | Horizontal rule |
| `BlockQuote` | Block quote with nested children |
| `Table` | Table with headers and rows |

### Methods

| Signature | Description |
|---|---|
| `fn sections(&self) -> impl Iterator` | Iterates over `(heading, body_slice)` pairs from a `Document` |
| `fn metadata(&self) -> Option<MdMeta>` | Extracts metadata from bold key-value paragraphs |
| `fn text_content(&self) -> String` | Recursively collects all plain text content |
