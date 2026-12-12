# Ogg

Cargo feature: ogg. See [feature profiles](../../FEATURES.md).

## What the code does

Checks the `OggS` capture pattern and preserves the bytes.

## How to use it

The pass-through routines are crate-internal. The shared format registry recognizes the name, but there is no public codec or CLI conversion.

## Limits

No CRC, packet, or codec inspection and no Vorbis decoder. Generic Ogg support does not imply Vorbis support.

[Source module](../../../src/media/ogg/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
