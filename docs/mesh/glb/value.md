# GLB — Data model

[Format guide](README.md) · [`value.rs`](../../../src/mesh/glb/value.rs)

A native `GlbDocument` owns the original byte sequence. Passing the document through
does not mean the parser decoded its scene, materials, skin or animations.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**Ownership:** `as_bytes()` borrows the bytes owned by the native document. No editable
scene tree is present in that type. Keep bytes for archival copying and use a separate
geometry result if the caller needs positions, accepting that the projection omits most
scene data.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn as_bytes(&self) -> &[u8]` | [value.rs:8](../../../src/mesh/glb/value.rs#L8) |
