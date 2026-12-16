# GLB

Cargo feature: glb. See [feature profiles](../../FEATURES.md).

## What the code does

Native read checks the GLB 2 header and reported length; native write returns the stored bytes. The geometry reader exports positions and optional indices from a limited subset of the first mesh primitive.

## How to use it

Use `api::parse_bytes(Format::Glb, bytes)` or the CLI to produce JSON geometry from a supported input. Use `omnifile::mesh::glb::{read, write}` when only passing through the container.

## Limits

This is not a full glTF scene importer. Accessor layouts, materials, normals, animation, skins and scene transforms are not fully covered. Geometry decoding has a known panic on malformed input; do not treat it as validation of untrusted GLB. There is no native generation of new GLB meshes.

[Source module](../../../src/mesh/glb/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)

## Implementation modules

- [Parser](parser.md)
- [Data model](value.md)
- [Writer](writer.md)
