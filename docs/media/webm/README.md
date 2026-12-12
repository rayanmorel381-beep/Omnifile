# WebM

Cargo feature: webm. See [feature profiles](../../FEATURES.md).

## What the code does

Checks the EBML header signature and preserves the bytes.

## How to use it

The pass-through routines are crate-internal. The shared format registry recognizes the name, but there is no public codec or CLI conversion.

## Limits

No WebM document-type or track validation, remuxing, or video transcoding.

[Source module](../../../src/media/webm/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
