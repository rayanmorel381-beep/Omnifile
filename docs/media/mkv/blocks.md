# Matroska — Clusters and packets

[Format guide](README.md) · [`blocks.rs`](../../../src/media/mkv/blocks.rs) · [`binary.rs`](../../../src/media/mkv/binary.rs)

Reads finite clusters and unlaced SimpleBlock packets with track references and
timestamps. The exchange representation stores encoded bytes as hex, not PCM or decoded
video frames.

See also: [Track metadata](tracks.md) · [Writer](writer.md).

## Contract in practice

**Timing:** a block's signed relative timestamp is added to the cluster timestamp. In
the exchange map, `timestamp_ticks` is the resulting tick count; multiply by
`info.timestamp_scale_ns` for nanoseconds. `payload_hex` stores the complete encoded
packet, with keyframe, invisible and discardable flags kept separately.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn read(raw: &[u8], tracks: &BTreeSet<u64>, output: &mut Vec<OmniValue>) -> Result<()>` | [blocks.rs:41](../../../src/media/mkv/blocks.rs#L41) |
| `pub(super) fn write( packets: &[OmniValue], tracks: &BTreeSet<u64>, out: &mut Vec<u8>, ) -> Result<()>` | [blocks.rs:74](../../../src/media/mkv/blocks.rs#L74) |
| `pub(super) fn hex(data: &[u8]) -> String` | [binary.rs:3](../../../src/media/mkv/binary.rs#L3) |
| `pub(super) fn unhex(text: &str, max: usize) -> Result<Vec<u8>>` | [binary.rs:13](../../../src/media/mkv/binary.rs#L13) |
