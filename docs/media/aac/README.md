# AAC / ADTS

Cargo feature: aac. See [feature profiles](../../FEATURES.md).

## What the code does

Checks an ADTS sync pattern at the start of the buffer.

## How to use it

The pass-through routines are crate-internal. The shared format registry recognizes the name, but there is no public codec or CLI conversion.

## Limits

AAC frame decoding, audio validation beyond the signature, and conversion to other formats are not implemented.

[Source module](../../../src/media/aac/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
