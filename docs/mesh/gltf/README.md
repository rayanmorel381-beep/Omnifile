# glTF

Cargo feature: gltf. See [feature profiles](../../FEATURES.md).

## What the code does

The native reader checks UTF-8 and looks for asset and version markers. It retains the original bytes for unchanged output.

## How to use it

The pass-through is crate-internal. The shared registry recognizes glTF, but there is no public read/write codec.

## Limits

No structural JSON verification, buffer/image resolution, scene interpretation, or shared geometry conversion is implemented for textual glTF.

[Source module](../../../src/mesh/gltf/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)

## Exact native acceptance check

Requires UTF-8 and the quoted strings `asset` and `version` somewhere in it. There is no
JSON parse or buffer resolution at this native boundary. The module is crate-internal.

On success, the native path returns the input unchanged. It does not repair
the format or produce an independently encoded file.
