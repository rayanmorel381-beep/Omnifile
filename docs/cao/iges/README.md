# IGES

Cargo feature: iges. See [feature profiles](../../FEATURES.md).

## What the code does

The native reader checks the fixed-width ASCII record envelope and decodes supported untransformed point (116) and straight-line (110) entities. The native writer returns the original bytes unchanged.

## How to use it

Use `api::parse_bytes(Format::Iges, bytes)` or `omnifile model.igs iges json > model.json` to inspect decoded geometry. The native entry point is `omnifile::cao::iges::read`.

## Limits

Inputs are limited to 32 MiB. This is not a full IGES interpreter: it does not reconstruct curves, surfaces, transformations or assemblies. No shared IGES generation is available.

[Source module](../../../src/cao/iges/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)

## Implementation modules

- [Parser](parser.md)
- [Data model](value.md)
- [Writer](writer.md)
