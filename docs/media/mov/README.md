# QuickTime / MOV

Cargo feature: mov. See [feature profiles](../../FEATURES.md).

## Native reader and writer

Native modern, unfragmented QuickTime files with the qt file-type brand. The shared ISO BMFF reader validates track metadata, sample layout and chunk bounds; the writer rebases offsets and re-emits encoded packets.

## Omni API and CLI

Use api::parse_bytes(Format::Mov, bytes) for validation and an editable
Omni value, then api::format_bytes(Format::Mov, &value) to emit a file.
The CLI can export to JSON and rebuild the supported profile from that JSON.

## Model and limits

Representation: container=mov, boxes, tracks. Boxes are authoritative. Legacy brandless QuickTime, compressed movie headers, external data references and fragmentation are rejected. No video or audio transcoding.

[Source module](../../../src/media/mov/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
