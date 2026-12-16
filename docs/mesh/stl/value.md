# STL — Data model

[Format guide](README.md) · [`value.rs`](../../../src/mesh/stl/value.rs)

A `StlTriangle` contains a normal, three vertices and an attribute word; coordinates are
represented as f64 in memory. An attribute word is not interpreted as color and the
format carries no inferred unit.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**Precision:** imported binary f32 samples are represented as f64 internally without
adding precision. ASCII can represent f64 coordinates directly. Keep the 16-bit binary
attribute word if preserving that field matters; no interpretation as a material or
units is performed.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn values(&self) -> impl Iterator<Item = f64> + '_` | [value.rs:14](../../../src/mesh/stl/value.rs#L14) |
