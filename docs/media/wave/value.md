# WAV — Data model

[Format guide](README.md) · [`value.rs`](../../../src/media/wave/value.rs) · [`codec.rs`](../../../src/media/wave/codec.rs)

The native `Wave` exposes channels, sample rate, bit depth and a borrowed interleaved
PCM slice. The shared exchange adapter carries the PCM bytes as hex under an independent
8 MiB limit.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**JSON contract:** `audio_format` is `riff-wave-pcm`; `channels`, `sample_rate`,
`bits_per_sample` describe the borrowed PCM stream and `pcm_hex` is an array of hex
blocks. In a stereo 16-bit file each frame consumes four bytes. Endianness and the
unsigned convention for 8-bit RIFF PCM matter when sending samples to another codec.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn layout(&self) -> Result<(u16, u32), ConvertError>` | [value.rs:13](../../../src/media/wave/value.rs#L13) |
| `pub(crate) fn validate(input: &[u8]) -> Result<(), ConvertError>` | [codec.rs:4](../../../src/media/wave/codec.rs#L4) |
| `pub(crate) fn parse(input: &[u8]) -> Result<OmniValue, ConvertError>` | [codec.rs:15](../../../src/media/wave/codec.rs#L15) |
| `pub(crate) fn write(value: &OmniValue) -> Result<Vec<u8>, ConvertError>` | [codec.rs:43](../../../src/media/wave/codec.rs#L43) |
