# FBX

Cargo feature: fbx. See [feature profiles](../../FEATURES.md).

## What the code does

The native reader checks for the binary signature or an ASCII FBX header marker, then keeps the original bytes. Native write returns those bytes.

## How to use it

Use `omnifile::mesh::fbx::{read, write}` only for byte preservation.

## Limits

No node extraction, mesh decoding, animation, or shared conversion. The header check is not full validation.

[Source module](../../../src/mesh/fbx/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)

## Exact native acceptance check

Matches either the binary FBX prefix or the text marker `FBXHeaderExtension` in UTF-8.
The native document exposes unchanged bytes; it does not expose scene nodes or vertex
data.

On success, the native path returns the input unchanged. It does not repair
the format or produce an independently encoded file.
