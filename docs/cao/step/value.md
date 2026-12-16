# STEP — Data model

[Format guide](README.md) · [`value.rs`](../../../src/cao/step/value.rs)

The native document retains both source bytes and a limited geometry view. Encoding the
view as JSON does not capture unsupported entities or their relationships.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**Use the correct view:** `geometry()` borrows the point or line projection.
`as_bytes()` borrows the original Part 21 input, so it remains the source of truth for
unsupported surfaces, topology or assembly relationships.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn as_bytes(&self) -> &[u8]` | [value.rs:11](../../../src/cao/step/value.rs#L11) |
| `pub fn geometry(&self) -> &GeometryDocument` | [value.rs:14](../../../src/cao/step/value.rs#L14) |
