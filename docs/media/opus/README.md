# Ogg / Opus

Cargo feature: opus. See [feature profiles](../../FEATURES.md).

## What the code does

Checks for `OggS` plus an `OpusHead` marker and preserves the bytes.

## How to use it

The pass-through routines are crate-internal. The shared format registry recognizes the name, but there is no public codec or CLI conversion.

## Limits

No Ogg page validation, Opus packet decoding, or shared audio conversion.

[Source module](../../../src/media/opus/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
