# Wavefront OBJ

Cargo feature: obj. See [feature profiles](../../FEATURES.md).

## What the code does

The native reader handles positions, texture coordinates, normals, object/group boundaries, and polygon faces. It supports relative face indices and triangulates polygons as a fan. The native writer emits the model as OBJ.

## How to use it

Use `omnifile::mesh::obj::{read, write}` for native geometry, or `omnifile model.obj obj json > model.json`. CSV/TSV export emits one row per decoded vertex.

## Limits

The input cap is 32 MiB. Concave polygons are not robustly triangulated, MTL files are not loaded, and the vertex table is not a complete mesh representation. Shared JSON-to-OBJ writing is not available.

[Source module](../../../src/mesh/obj/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)

## Implementation modules

- [Parser](parser.md)
- [Data model](value.md)
- [Writer](writer.md)

[Related tests](../../../tests/geometry_exports.rs).
