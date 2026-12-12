# BREP

Cargo feature: brep. See [feature profiles](../../FEATURES.md).

## What the code does

The native reader accepts a nonempty byte sequence and stores it in a BrepDocument. Native write returns those bytes unchanged.

## How to use it

Use `omnifile::cao::brep::{read, write}` to carry existing bytes through. There is no shared conversion or validation route for BREP.

## Limits

A successful read does not validate BREP syntax. No faces, solids, surfaces, or topology are decoded or generated.

[Source module](../../../src/cao/brep/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
