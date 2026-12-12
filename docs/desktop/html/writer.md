# HTML — Writer

[Rust source](../../../src/desktop/html/writer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `html` Cargo feature in the standard profile. This is a native writer helper. Use the core facade when converting across formats, and check the target format’s fidelity limits.

## `HtmlNode<'a>`

Node tree for writing HTML output.

```
pub enum HtmlNode<'a> {
    Element {
        tag: &'a str,
        attrs: Vec<(&'a str, &'a str)>,
        children: Vec<HtmlNode<'a>>,
    },
    SelfClosing {
        tag: &'a str,
        attrs: Vec<(&'a str, &'a str)>,
    },
    Text(&'a str),
    Comment(&'a str),
    Doctype(&'a str),
    Raw(&'a str),
}
```

## `write_html`

Serializes an `HtmlNode` tree into an HTML string.

```
pub fn write_html(nodes: &[HtmlNode<'_>]) -> String
```

## Previews and conversions

Use `omnifile::api::render_page` for a styled preview of an `OmniValue`,
`omnifile::api::convert` for file conversion, and `omnifile::api::render_md_html`
for an escaped Markdown-to-HTML fragment. Omni maps the source to HTML;
the native writer handles HTML serialization and the page template.

The writer also provides HTML escaping, table-row and JavaScript-literal helpers.
