# AAC / ADTS

Cargo feature: aac. See [feature profiles](../../FEATURES.md).

## Native reader and writer

One ADTS header and encoded AAC payload per frame. The native reader checks sync bits, sample-rate index, channel configuration, frame boundaries and complete consumption. The writer emits the retained headers with frame lengths recalculated from the payload.

## Omni API and CLI

Use api::parse_bytes(Format::Aac, bytes) for validation and an editable
Omni value, then api::format_bytes(Format::Aac, &value) to emit a file.
The CLI can export to JSON and rebuild the supported profile from that JSON.

## Model and limits

Representation: aac-adts-frames-v1. Frames carry header_hex, payload_hex, sample_rate_hz, channel_configuration and audio_object_type. Header and payload are authoritative. Profiles with ADTS CRC, multiple raw blocks per frame, or in-band channel configuration are rejected. No AAC-to-PCM decoder or AAC encoder.

[Source module](../../../src/media/aac/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
