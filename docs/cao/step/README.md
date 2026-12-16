# STEP

Cargo feature: step. See [feature profiles](../../FEATURES.md).

## What the code does

The native reader checks the UTF-8 Part 21 envelope and builds geometry from supported Cartesian points and straight edges. It also retains the original input. Native write re-emits that input unchanged.

## How to use it

Use `api::parse_bytes(Format::Step, bytes)` for an OmniValue model or `omnifile model.step step json > model.json` for a text projection. `omnifile::cao::step::read` exposes the native document.

## Limits

The reader caps inputs at 32 MiB and point counts at 250,000. It does not reconstruct solids, trimmed surfaces, assembly transforms, or a full STEP model. There is no JSON-to-STEP writer.

[Source module](../../../src/cao/step/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)

## Implementation modules

- [Parser](parser.md)
- [Data model](value.md)
- [Writer](writer.md)
