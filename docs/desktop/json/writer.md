# JSON — Writer

[Rust source](../../../src/desktop/json/writer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `json` Cargo feature in the standard profile. This is a native writer helper. Use the core facade when converting across formats, and check the target format’s fidelity limits.

## `JsonNode<'a>`

Owned node tree for writing JSON output.

```
pub enum JsonNode<'a> {
    Null,
    Bool(bool),
    Number(f64),
    String(&'a str),
    Array(Vec<JsonNode<'a>>),
    Object(Vec<(&'a str, JsonNode<'a>)>),
}
```

## `write_json`

Serializes a `JsonNode` tree into a compact JSON string.

```
pub fn write_json(node: &JsonNode<'_>) -> String
```

### Behavior

- Produces compact output (no pretty-printing)
- Strings are escaped via `write_string`:
  - `"`, `\`, control characters (`\n`, `\r`, `\t`, `\u0008`, `\u000c`)
  - Characters below `0x20` are encoded as `\u00XX`
- Numbers use Rust's default `f64` formatting
- Arrays and objects are comma-separated with no trailing comma

The owned document writer and convenience object/array writers live alongside the borrowed node writer. See [the document guide](document.md).

The CLI indents JSON output by default. Use --compact before the input path
for compact output. The public pretty_json function indents an existing JSON
document without reordering keys or normalizing numbers and string escapes.
The compact writer remains available. JSON data itself does not allow comments.

The native writer, document writer and Omni writer share the same encoder.
Omni signed integers are emitted directly as decimal digits, without an
intermediate float; owned documents retain their original numeric spellings.
The byte-preserving pretty-printer remains separate: it only changes
whitespace around existing tokens.
