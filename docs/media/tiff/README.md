# TIFF

Cargo feature: tiff. See [feature profiles](../../FEATURES.md).

## What the code does

Checks the classic little- or big-endian TIFF signature and preserves the original bytes.

## How to use it

The pass-through routines are crate-internal. The shared format registry recognizes the name, but there is no public codec or CLI conversion.

## Limits

No IFD, strip/tile, or pixel decoding. BigTIFF and raster conversion are not implemented.

[Source module](../../../src/media/tiff/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
