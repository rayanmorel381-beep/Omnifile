# GLB — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/mesh/glb/writer.rs)

Returns the stored GLB bytes unchanged. Does not rebuild JSON/BIN chunks from a modified
geometry model or produce a new scene.

See also: [Data model](value.md) · [Parser](parser.md).

## Contract in practice

**Round-trip guarantee:** the bytes supplied to successful native container read are the
bytes returned by native write. There is no GLB writer accepting a `GeometryDocument` or
the JSON projection. Re-exporting the opaque input is not the same operation as changing
the mesh.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn write(document: &GlbDocument) -> ExchangeResult<Vec<u8>>` | [writer.rs:5](../../../src/mesh/glb/writer.rs#L5) |
