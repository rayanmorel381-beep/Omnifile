# OBJ — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/mesh/obj/parser.rs)

Reads positions, UVs, normals, groups and face triplets; face references can use
negative relative indices. Groups are converted to indexed meshes and polygon faces are
triangulated as a fan, which is not a robust concave polygon tessellator.

See also: [Data model](value.md) · [Writer](writer.md).

## Contract in practice

**OBJ corner order:** a face such as `f 1/2/3 4/5/6 7/8/9` refers to separate position,
UV and normal tables. Negative references are relative to the data read so far. The
output uses one index into combined vertices; object/group boundaries divide emitted
parts and unused positions can remain as points.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn read(input: &[u8]) -> ExchangeResult<GeometryDocument>` | [parser.rs:8](../../../src/mesh/obj/parser.rs#L8) |

## Inspect a native mesh and export its vertices

```rust
use omnifile::{api::{convert, Format}, mesh::obj};

let input = b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
let native = obj::read(input).unwrap();
assert_eq!(native.parts[0].mesh.as_ref().unwrap().indices, [0, 1, 2]);
assert!(String::from_utf8(convert(Format::Obj, Format::Csv, input).unwrap())
    .unwrap().lines().count() >= 4);
```
