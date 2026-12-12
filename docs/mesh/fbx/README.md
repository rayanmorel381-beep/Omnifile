# FBX

Cargo feature: fbx. See [feature profiles](../../FEATURES.md).

## What the code does

The native reader checks for the binary signature or an ASCII FBX header marker, then keeps the original bytes. Native write returns those bytes.

## How to use it

Use `omnifile::mesh::fbx::{read, write}` only for byte preservation.

## Limits

No node extraction, mesh decoding, animation, or shared conversion. The header check is not full validation.

[Source module](../../../src/mesh/fbx/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
