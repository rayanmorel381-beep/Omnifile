# WebM

Cargo feature: webm. See [feature profiles](../../FEATURES.md).

## Native reader and writer

Native bounded EBML parsing checks DocType and supported track codec IDs: VP8/VP9/AV1, Vorbis and Opus. The writer rebuilds WebM with its own DocType, retaining packet data, signed timestamps and supported BlockGroup records, including Opus discard padding.

## Omni API and CLI

Use api::parse_bytes(Format::Webm, bytes) for validation and an editable
Omni value, then api::format_bytes(Format::Webm, &value) to emit a file.
The CLI can export to JSON and rebuild the supported profile from that JSON.

## Model and limits

Representation: container=webm, info, tracks, packets. Does not recreate cue indexes and arbitrary EBML metadata. Lacing, encrypted payloads and unsupported BlockGroup extensions are rejected. No elementary audio/video transcoding. See the [WebM Container Guidelines](https://www.webmproject.org/docs/container/).

[Source module](../../../src/media/webm/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
