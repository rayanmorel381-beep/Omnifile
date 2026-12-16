# OBJ — Data model

[Format guide](README.md) · [`value.rs`](../../../src/mesh/obj/value.rs)

Deduplicates a vertex within a group by its position, UV and normal index tuple. Two
faces can therefore reference the same position while keeping distinct UVs or normals;
vertex and index budgets bound the resulting mesh.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**Concrete distinction:** corners `1/1/1` and `1/2/1` share a source position but
require separate indexed vertices for a UV seam. The parser caps positions/attributes at
250,000 and triangulated indices at 1,500,000. The file format does not declare physical
units in this path.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn add(&mut self, key: FaceRef, vertex: Vertex) -> ExchangeResult<()>` | [value.rs:20](../../../src/mesh/obj/value.rs#L20) |
| `pub fn finish(self, index: usize) -> GeometryPart` | [value.rs:37](../../../src/mesh/obj/value.rs#L37) |
