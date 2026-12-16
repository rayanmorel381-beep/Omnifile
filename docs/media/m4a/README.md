# M4A audio container

Cargo feature: m4a. See [feature profiles](../../FEATURES.md).

## Native reader and writer

Native unfragmented ISO BMFF audio-only files: recognized brands, validated sound tracks, sample tables, and byte offsets. The writer rebuilds the container and rebases chunk offsets while retaining compressed audio packets.

## Omni API and CLI

Use api::parse_bytes(Format::M4a, bytes) for validation and an editable
Omni value, then api::format_bytes(Format::M4a, &value) to emit a file.
The CLI can export to JSON and rebuild the supported profile from that JSON.

## Model and limits

Representation: container=m4a, boxes, tracks. Boxes are authoritative and tracks are derived. Supports M4A/M4B and common ISO BMFF audio brands, not movies renamed as M4A. Encrypted, fragmented and external-reference files are outside the shared profile; no AAC/ALAC signal decoder.

[Source module](../../../src/media/m4a/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
