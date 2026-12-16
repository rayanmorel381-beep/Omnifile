# IGES — Data model

[Format guide](README.md) · [`value.rs`](../../../src/cao/iges/value.rs)

The native document keeps both original bytes and the limited decoded geometry. JSON
export uses the decoded projection; it is not a serializable replacement for the
complete IGES contents.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**Use the correct view:** `geometry()` borrows the shared CAD projection; `as_bytes()`
borrows the original IGES file. Downstream JSON users can inspect point/line parts and
their indices but cannot use them to reproduce entity definitions not parsed by this
codec.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn as_bytes(&self) -> &[u8]` | [value.rs:11](../../../src/cao/iges/value.rs#L11) |
| `pub fn geometry(&self) -> &GeometryDocument` | [value.rs:14](../../../src/cao/iges/value.rs#L14) |
