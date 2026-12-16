# Ogg

Cargo feature: ogg. See [feature profiles](../../FEATURES.md).

## Native reader and writer

Native page parsing validates capture patterns, version, flags, lacing lengths, CRC-32, logical-stream start/end and sequential page numbering. The writer rebuilds pages, checks segment lengths, recalculates checksums, and verifies the result.

## Omni API and CLI

Use api::parse_bytes(Format::Ogg, bytes) for validation and an editable
Omni value, then api::format_bytes(Format::Ogg, &value) to emit a file.
The CLI can export to JSON and rebuild the supported profile from that JSON.

## Model and limits

Representation: ogg-pages-v1. Each page carries flags, signed granule (including -1), serial, sequence, laces_hex and an array of payload_hex chunks. Whole files up to 32 MiB/16,384 pages. Codec payloads are preserved, not decoded. See [RFC 3533](https://www.rfc-editor.org/rfc/rfc3533).

[Source module](../../../src/media/ogg/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
