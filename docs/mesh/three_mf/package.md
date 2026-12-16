# 3MF — Package operations

[Format guide](README.md) · [`parser.rs`](../../../src/mesh/three_mf/parser.rs) · [`value.rs`](../../../src/mesh/three_mf/value.rs) · [`writer.rs`](../../../src/mesh/three_mf/writer.rs)

Checks for an OPC-style ZIP containing the content-types part, exposes bounded
named-part reads, and can write the original package bytes unchanged. It neither
resolves 3MF relationships nor reads model geometry. Use ZIP-level inspection only if
the caller needs package members without a mesh model.

## Current scope

The named-part reader operates on ZIP bytes and enforces the requested
expanded-size limit. The [package test](../../../src/mesh/three_mf/tests.rs)
checks reading a DEFLATE member and writing back the original container.
A successful package read neither validates nor exports a 3D model.

## Contract in practice

**Access boundary:** read, bounded part lookup and unchanged write are crate-internal
even where an item is declared `pub` inside the private module. The shared format
registry recognizes the name, but it does not dispatch 3MF as geometry. Use public ZIP
package inspection for raw named entries, not for triangle extraction.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn read(input: &[u8]) -> ExchangeResult<ThreeMfDocument>` | [parser.rs:6](../../../src/mesh/three_mf/parser.rs#L6) |
| `pub fn as_bytes(&self) -> &[u8]` | [value.rs:10](../../../src/mesh/three_mf/value.rs#L10) |
| `pub fn read_part(&self, name: &str, max_bytes: usize) -> Result<Vec<u8>, ZipError>` | [value.rs:16](../../../src/mesh/three_mf/value.rs#L16) |
| `pub fn write(document: &ThreeMfDocument) -> ExchangeResult<Vec<u8>>` | [writer.rs:5](../../../src/mesh/three_mf/writer.rs#L5) |
