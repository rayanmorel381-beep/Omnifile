# Ogg / Opus

Cargo feature: opus. See [feature profiles](../../FEATURES.md).

## Native reader and writer

Checks Ogg page integrity and verifies packet boundaries, OpusHead, OpusTags and audio TOC framing. Keeps the packet bytes, pre-skip, source sample rate and gain; the writer rebuilds the Ogg stream and revalidates the Opus layer.

## Omni API and CLI

Use api::parse_bytes(Format::Opus, bytes) for validation and an editable
Omni value, then api::format_bytes(Format::Opus, &value) to emit a file.
The CLI can export to JSON and rebuild the supported profile from that JSON.

## Model and limits

Uses the Ogg page model with derived opus metadata. Whole mono/stereo Ogg Opus version 1 (mapping family 0); no multichannel, chained or multiplexed streams. No PCM decoding or Opus encoding. See [RFC 7845](https://www.rfc-editor.org/rfc/rfc7845).

[Source module](../../../src/media/opus/mod.rs) · [Format support matrix](../../FORMAT_SUPPORT.md)
