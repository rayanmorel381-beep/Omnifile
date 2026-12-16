# PLY

Cargo feature: ply. See [feature profiles](../../FEATURES.md).

## What the code does

The native reader recognizes ASCII PLY 1.0; the native writer preserves source bytes. The geometry reader consumes vertex coordinates and triangulates supported face lists.

## How to use it

Use `api::parse_bytes(Format::Ply, bytes)` or CLI PLY-to-JSON for decoded geometry. Use `omnifile::mesh::ply::{read, write}` for byte preservation.

## Limits

Binary variants and arbitrary property layouts are not supported. This does not round-trip vertex colors or other arbitrary attributes and cannot generate new PLY geometry.

[Source module](../../../src/mesh/ply/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)

## Implementation modules

- [Parser](parser.md)
- [Data model](value.md)
- [Writer](writer.md)
