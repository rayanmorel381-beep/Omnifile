# PLY — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/mesh/ply/parser.rs)

Recognizes ASCII PLY 1.0 and exposes a separate reader for the supported position and
face layout. The geometry reader triangulates supported face lists; arbitrary properties
and binary PLY are not supported.

See also: [Data model](value.md) · [Writer](writer.md).

## Contract in practice

**Supported convention:** the reader treats the first three numeric vertex entries as
XYZ, then interprets a face row as a count followed by vertex indices and triangulates
by a fan. Header/property flexibility and supporting arbitrary columns are separate
features. Use native `read` only for an envelope check, not full mesh validation.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn read(input: &[u8]) -> ExchangeResult<PlyDocument>` | [parser.rs:6](../../../src/mesh/ply/parser.rs#L6) |
| `pub fn read_geometry(input: &[u8]) -> ExchangeResult<GeometryDocument>` | [parser.rs:21](../../../src/mesh/ply/parser.rs#L21) |
