# OBJ — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/mesh/obj/writer.rs)

Serializes supported parts and their geometry as OBJ text. Use the native writer for
this direction: exporting the vertex table to CSV or TSV discards topology, and the
shared JSON-to-OBJ route is not wired.

See also: [Data model](value.md) · [Parser](parser.md).

## Contract in practice

**Choice of destination:** the native `mesh::obj::write` takes a geometry document,
while the shared `Obj → Json` exposes its parts/geometry. `Obj → Csv` and `Obj → Tsv`
are one-row-per-vertex exports rather than an alternate serialization of all faces, UVs
and groups.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn write(document: &GeometryDocument) -> ExchangeResult<Vec<u8>>` | [writer.rs:8](../../../src/mesh/obj/writer.rs#L8) |
