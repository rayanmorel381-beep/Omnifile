# STL — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/mesh/stl/writer.rs)

Native APIs choose explicit ASCII or binary. Binary stores f32 positions, while ASCII
preserves f64 precision. Shared output uses binary when a nonzero attribute word
requires it, rejecting values it cannot represent exactly in that route.

See also: [Data model](value.md) · [Parser](parser.md).

## Contract in practice

**Choosing a writer:** force ASCII with `write_stl_ascii` when preserving f64
coordinates; force binary with `write_stl_binary` when emitting the standard fixed
record. The automatic JSON path rejects an inexact f32 conversion if output must be
binary to carry a nonzero attribute word.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn write_stl_ascii(triangles: &[StlTriangle]) -> Result<String, ConvertError>` | [writer.rs:22](../../../src/mesh/stl/writer.rs#L22) |
| `pub fn write_stl_binary(triangles: &[StlTriangle]) -> Result<Vec<u8>, ConvertError>` | [writer.rs:41](../../../src/mesh/stl/writer.rs#L41) |
| `pub(crate) fn write_omni(value: &OmniValue) -> Result<Vec<u8>, ConvertError>` | [writer.rs:59](../../../src/mesh/stl/writer.rs#L59) |
| `pub(crate) fn text_error() -> ConvertError` | [writer.rs:126](../../../src/mesh/stl/writer.rs#L126) |

## Preserve a binary facet attribute

```rust
use omnifile::api::{parse_stl, write_stl_binary, StlTriangle};

let triangle = StlTriangle {
    normal: [0.0, 0.0, 1.0],
    vertices: [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
    attribute: 7,
};
let output = write_stl_binary(&[triangle]).unwrap();
assert_eq!(parse_stl(&output).unwrap()[0].attribute, 7);
```
