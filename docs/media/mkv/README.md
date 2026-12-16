# Matroska (MKV)

Omnifile reads a supported EBML segment into tracks and timed packets and writes
the container back without decoding or re-encoding the compressed tracks.
The JSON exchange representation retains track metadata and packet payloads.

Limits: 32 MiB, 64 tracks, 65,536 blocks and finite clusters. Unlaced
SimpleBlock packets and BlockGroups with duration, reference blocks and
discard padding are supported. Lacing, other BlockGroup extensions, track
compression and encryption are rejected. Tags, attachments, chapters and
seek indexes are not preserved by reconstruction.

## Implementation modules

- [Parser](parser.md)
- [Track metadata](tracks.md)
- [Clusters and packets](blocks.md)
- [Writer](writer.md)

[Related tests](../../../src/media/mkv/tests.rs).
