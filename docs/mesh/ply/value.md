# PLY — Data model

[Format guide](README.md) · [`value.rs`](../../../src/mesh/ply/value.rs)

The native `PlyDocument` retains source bytes. Additional stored attributes are not part
of the decoded geometry merely because they remain in the original file.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**Two models:** `PlyDocument::as_bytes()` can preserve colors, ordering and other bytes
already in the file; the geometry value only represents decoded positions and supported
faces. Extra property bytes are not retained by rebuilding a separate geometry model.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn as_bytes(&self) -> &[u8]` | [value.rs:8](../../../src/mesh/ply/value.rs#L8) |
