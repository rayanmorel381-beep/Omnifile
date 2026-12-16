# STL

The STL codec reads a single ASCII solid or fixed-record binary STL and
writes either encoding through the native API. ASCII preserves f64
coordinates. Explicit binary output encodes coordinates as f32; the raw
attribute word is preserved. No unit, color or material is inferred.

The shared byte API supports STL ↔ JSON for up to 8,000 triangles.
It chooses ASCII to preserve precision, or binary if required by nonzero
attribute words and if the coordinates can be represented exactly as f32.
Use the native API for larger meshes (up to 1,000,000 triangles).

[Parser](../../../src/mesh/stl/parser.rs) · [Writer](../../../src/mesh/stl/writer.rs)

STL can also export a CSV or TSV vertex table. That table contains coordinates,
not a round-trippable triangle or material description. The native API is
`api::{parse_stl, write_stl_ascii, write_stl_binary}`.

[Source](../../../src/mesh/stl/mod.rs) · [Codec tests](../../../tests/stl_codec.rs)

## Implementation modules

- [Parser](parser.md)
- [Data model](value.md)
- [Writer](writer.md)

[Related tests](../../../tests/stl_codec.rs).
