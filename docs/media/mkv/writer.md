# Matroska — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/media/mkv/writer.rs) · [`tracks.rs`](../../../src/media/mkv/tracks.rs) · [`blocks.rs`](../../../src/media/mkv/blocks.rs)

Builds EBML headers, segment information, tracks and clusters from the exchange
representation. Output is a reconstructed container; tags, attachments, chapters and
seek indexes are not preserved.

See also: [Parser](parser.md).

## Contract in practice

**Write contract:** build from `container`, `info`, `tracks` and `packets`. Reject
unsupported or missing track references and invalid timestamps/flags; do not generate
placeholder media. The file cap is 32 MiB, with limits of 64 tracks, 65,536 packets, 8
MiB packet payload and 1 MiB codec-private data.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn write_omni(value: &OmniValue) -> Result<Vec<u8>>` | [writer.rs:55](../../../src/media/mkv/writer.rs#L55) |
| `pub(super) fn read(mut raw: &[u8]) -> Result<(Vec<OmniValue>, BTreeSet<u64>)>` | [tracks.rs:136](../../../src/media/mkv/tracks.rs#L136) |
| `pub(super) fn write(tracks: &[OmniValue]) -> Result<(Vec<u8>, BTreeSet<u64>)>` | [tracks.rs:151](../../../src/media/mkv/tracks.rs#L151) |
