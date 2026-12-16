# DXF — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/cao/dxf/writer.rs)

Writes supported straight-line geometry as ASCII DXF output. This is a native
implementation, separate from read-only shared geometry/vertex export; there is no
shared Omni-to-DXF round trip.

See also: [Parser](parser.md).

## Contract in practice

**Current contract:** emit an ASCII header and ENTITIES section, pair indices from the
first mesh and write each complete pair as a LINE using layer 0. Out-of-range indices
fail. This code is internal and should not be advertised as a shared writable DXF codec.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn write(document: &GeometryDocument) -> ExchangeResult<Vec<u8>>` | [writer.rs:3](../../../src/cao/dxf/writer.rs#L3) |
