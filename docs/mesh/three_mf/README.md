# 3MF

Cargo feature: three_mf. See [feature profiles](../../FEATURES.md).

## What the code does

The native reader opens the archive with Omni's ZIP reader, checks for `[Content_Types].xml`, and retains the original package. The native document allows bounded in-memory part reads and the writer returns the original bytes.

## How to use it

The package routines are crate-internal. Use the public ZIP module if you only need to inspect ZIP member bytes; it does not interpret 3MF.

## Limits

No model geometry conversion, relationship resolution, or model generation. A ZIP/content-types check is not conformance validation.

[Source module](../../../src/mesh/three_mf/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)

## Implementation modules

- [Package operations](package.md)

[Related tests](../../../src/mesh/three_mf/tests.rs).
