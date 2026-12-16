# Parasolid

Cargo feature: parasolid. See [feature profiles](../../FEATURES.md).

## What the code does

The native reader stores nonempty bytes and the native writer returns them unchanged.

## How to use it

Use `omnifile::cao::parasolid::{read, write}` for existing bytes. The format registry recognizes `x_t` and `x_b`.

## Limits

No textual or binary Parasolid parsing, geometry conversion, or file generation is implemented.

[Source module](../../../src/cao/parasolid/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)

## Exact native acceptance check

Any nonempty byte slice can become a native document. No X_T or X_B syntax or version is
validated.

On success, the native path returns the input unchanged. It does not repair
the format or produce an independently encoded file.
