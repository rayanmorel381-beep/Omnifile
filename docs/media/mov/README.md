# QuickTime / MOV

Cargo feature: mov. See [feature profiles](../../FEATURES.md).

## What the code does

Checks for `ftyp` at the first box and preserves the byte stream.

## How to use it

The pass-through routines are crate-internal. The shared format registry recognizes the name, but there is no public codec or CLI conversion.

## Limits

Does not inspect tracks or convert containers. Some valid MOV layouts do not start with this box and are outside the current subset.

[Source module](../../../src/media/mov/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
