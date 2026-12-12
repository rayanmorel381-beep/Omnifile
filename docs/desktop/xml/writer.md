# XML — Writer

[Rust source](../../../src/desktop/xml/writer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `xml` Cargo feature in the standard profile. This is a native writer helper. Use the core facade when converting across formats, and check the target format’s fidelity limits.

## `XmlNode<'a>`

Node tree for writing XML output.

```
pub enum XmlNode<'a> {
    Element {
        tag: &'a str,
        attrs: Vec<(&'a str, &'a str)>,
        children: Vec<XmlNode<'a>>,
    },
    SelfClosing {
        tag: &'a str,
        attrs: Vec<(&'a str, &'a str)>,
    },
    Text(&'a str),
    Comment(&'a str),
    Cdata(&'a str),
    ProcessingInstruction { target: &'a str, data: &'a str },
    Raw(&'a str),
}
```

## `write_xml`

Serializes an `XmlNode` tree into an XML string.

```
pub fn write_xml(nodes: &[XmlNode<'_>], declaration: bool) -> String
```

### Parameters

| Parameter | Type | Description |
|---|---|---|
| `nodes` | `&[XmlNode<'_>]` | Root-level nodes to serialize |
| `declaration` | `bool` | If `true`, prepends `<?xml version="1.0" encoding="UTF-8"?>` |

### Behavior

- Elements render as `<tag attrs>children</tag>`
- Self-closing elements render as `<tag attrs />`
- Text content is written as-is (no escaping)
- Comments render as `<!-- content -->`
- CDATA sections render as `<![CDATA[content]]>`
- Processing instructions render as `<?target data?>`
- `Raw` nodes inject content verbatim
