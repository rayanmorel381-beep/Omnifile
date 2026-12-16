# AIFF — Data model

[Format guide](README.md) · [`value.rs`](../../../src/media/aiff/value.rs)

The native `Aiff` describes channels, sample rate, bit depth and borrowed interleaved
PCM. The native representation is useful when sample fidelity matters more than
preserving ancillary chunks.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**PCM contract:** all channels in a frame occur consecutively; every sample is signed,
big-endian and 8/16/24/32 bits. A three-channel frame at 24 bits therefore consumes nine
bytes. Zero rate/channels and partial frames fail native writing. The shared WAV route
has tighter channel constraints than the native AIFF structure.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn frames(&self) -> Result<u32, ConvertError>` | [value.rs:13](../../../src/media/aiff/value.rs#L13) |
