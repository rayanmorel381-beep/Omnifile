# Matroska — Track metadata

[Format guide](README.md) · [`tracks.rs`](../../../src/media/mkv/tracks.rs)

Validates the track set and interprets supported video/audio metadata and codec private
bytes. Track compression and encryption are rejected; encoded track contents are not
decoded.

See also: [Parser](parser.md) · [Clusters and packets](blocks.md).

## Contract in practice

**Identifiers:** packets address tracks by their track numbers, not by zero-based array
indexes. Reading and writing build a set of valid track numbers; a packet referencing a
track absent from the model cannot be written correctly. The codec-private data remains
encoded.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn read(mut raw: &[u8]) -> Result<(Vec<OmniValue>, BTreeSet<u64>)>` | [tracks.rs:136](../../../src/media/mkv/tracks.rs#L136) |
| `pub(super) fn write(tracks: &[OmniValue]) -> Result<(Vec<u8>, BTreeSet<u64>)>` | [tracks.rs:151](../../../src/media/mkv/tracks.rs#L151) |
