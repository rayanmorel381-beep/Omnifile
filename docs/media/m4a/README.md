# M4A

Cargo feature: m4a. See [feature profiles](../../FEATURES.md).

## What the code does

Checks for `ftyp` at the first box and preserves the byte stream.

## How to use it

The pass-through routines are crate-internal. The shared format registry recognizes the name, but there is no public codec or CLI conversion.

## Limits

Does not inspect the brands, track tables or media payloads. There is no shared M4A conversion.

[Source module](../../../src/media/m4a/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
