# STL — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/mesh/stl/parser.rs)

Reads a single ASCII solid or fixed-size binary facets and validates the shape of the
input. The triangle path retains normals, vertices and the binary attribute word.
Coordinate-only table export is a separate, lossy projection.

See also: [Data model](value.md) · [Writer](writer.md).

## Contract in practice

**Record distinction:** binary STL uses an 80-byte header, a little-endian facet count
and 50 bytes per triangle. The text reader interprets `facet normal` and three vertex
positions. The JSON bridge limits exchange to 8,000 triangles; native decode has a
separate one-million-triangle cap.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn parse_stl(input: &[u8]) -> Result<Vec<StlTriangle>, ConvertError>` | [parser.rs:6](../../../src/mesh/stl/parser.rs#L6) |
| `pub(crate) fn validate_omni(input: &[u8]) -> Result<(), ConvertError>` | [parser.rs:110](../../../src/mesh/stl/parser.rs#L110) |
| `pub(crate) fn parse_omni(input: &[u8]) -> Result<OmniValue, ConvertError>` | [parser.rs:114](../../../src/mesh/stl/parser.rs#L114) |
| `pub(crate) fn read_geometry( input: &[u8], ) -> Result<crate::core::omni::geometry::GeometryDocument, ConvertError>` | [parser.rs:148](../../../src/mesh/stl/parser.rs#L148) |
