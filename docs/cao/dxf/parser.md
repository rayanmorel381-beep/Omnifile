# DXF — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/cao/dxf/parser.rs) · [`value.rs`](../../../src/cao/dxf/value.rs)

Extracts LINE entities from ENTITIES and forms a shared line mesh, with two vertices per
line and default Z of zero. It does not expand block references, curves or drawing
annotations.

See also: [Writer](writer.md).

## Contract in practice

**Model:** one LINE becomes a pair of line-topology vertex indices. X and Y must provide
the endpoints the parser supports; absent Z is zero. `Dxf → Json` retains line topology;
`Dxf → Csv` or TSV retains the coordinates only.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn read(input: &[u8]) -> ExchangeResult<GeometryDocument>` | [parser.rs:8](../../../src/cao/dxf/parser.rs#L8) |
| `pub(crate) fn document(mesh: Mesh) -> GeometryDocument` | [value.rs:2](../../../src/cao/dxf/value.rs#L2) |
| `pub(crate) fn vertex(p: [f64; 3]) -> Vertex` | [value.rs:14](../../../src/cao/dxf/value.rs#L14) |

## Read one ASCII LINE as a point table

```rust
use omnifile::api::{convert, Format};

let drawing = b"0\nSECTION\n2\nENTITIES\n0\nLINE\n10\n0\n20\n0\n11\n1\n21\n2\n0\nENDSEC\n0\nEOF\n";
let table = convert(Format::Dxf, Format::Csv, drawing).unwrap();
assert_eq!(String::from_utf8(table).unwrap().lines().count(), 3);
```
