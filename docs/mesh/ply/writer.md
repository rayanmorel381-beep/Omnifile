# PLY — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/mesh/ply/writer.rs)

Copies the native document back unchanged. Does not write a newly generated polygon mesh
or reconstruct arbitrary properties from the JSON projection.

See also: [Data model](value.md) · [Parser](parser.md).

## Contract in practice

**Input and output:** `mesh::ply::write(&PlyDocument)` returns stored PLY bytes. That
writer does not accept a generic mesh. For example, an OBJ converted to the geometry
JSON model cannot be turned into PLY through this writer.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn write(document: &PlyDocument) -> ExchangeResult<Vec<u8>>` | [writer.rs:5](../../../src/mesh/ply/writer.rs#L5) |
