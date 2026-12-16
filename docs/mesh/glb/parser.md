# GLB — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/mesh/glb/parser.rs)

The container reader checks the GLB 2 envelope and declared length, while the separate
geometry reader reads positions and optional indices from a limited first-primitive
path. This is not a validation path for untrusted geometry; see the limitation in the
format README.

See also: [Data model](value.md) · [Writer](writer.md).

## Contract in practice

**Two entry points:** `read` returns the opaque container; `read_geometry` and shared
`Glb → Json` follow the supported mesh-accessor path. Use the first if preservation is
sufficient. The second does not traverse the whole node tree, apply animation or skin
vertices, and the known malformed-input panic remains a separate limitation.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn read(input: &[u8]) -> ExchangeResult<GlbDocument>` | [parser.rs:6](../../../src/mesh/glb/parser.rs#L6) |
| `pub fn read_geometry(input: &[u8]) -> ExchangeResult<GeometryDocument>` | [parser.rs:23](../../../src/mesh/glb/parser.rs#L23) |
