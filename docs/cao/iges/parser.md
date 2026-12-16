# IGES — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/cao/iges/parser.rs)

Checks the fixed-width ASCII IGES envelope and decodes supported untransformed point
(116) and straight-line (110) entities. Does not reconstruct curved surfaces,
transformations or assemblies.

See also: [Data model](value.md) · [Writer](writer.md).

## Contract in practice

**Projection:** directory/parameter data supplies details for supported point and line
entities. A line contributes two XYZ points and one line segment; entities requiring an
unsupported transform are not reconstructed as a complete CAD scene. The native document
separately holds source bytes.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn read(input: &[u8]) -> ExchangeResult<IgesDocument>` | [parser.rs:10](../../../src/cao/iges/parser.rs#L10) |
