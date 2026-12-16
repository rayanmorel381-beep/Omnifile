# DXF

Cargo feature: dxf. See [feature profiles](../../FEATURES.md).

## What the code does

The native reader extracts LINE entities from the ENTITIES section of an ASCII DXF and stores two vertices per line. Missing Z values are zero. The native writer emits LINE geometry.

## How to use it

The shared API supports DXF-to-JSON; DXF-to-CSV/TSV exports vertices as rows. Both the line parser and line writer are crate-internal.

## Limits

No binary DXF, curved entities, blocks, dimensions, or preservation of drawing metadata. Shared DXF output is not wired.

[Source module](../../../src/cao/dxf/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)

## Implementation modules

- [Lexer](lexer.md)
- [Parser](parser.md)
- [Writer](writer.md)

[Related tests](../../../tests/geometry_exports.rs).
