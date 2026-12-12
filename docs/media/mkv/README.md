# Matroska (MKV)

Omnifile reads a supported EBML segment into tracks and timed packets and writes
the container back without decoding or re-encoding the compressed tracks.
The JSON exchange representation retains track metadata and packet payloads.

Limits: 32 MiB, 64 tracks, 65,536 blocks, finite clusters and unlaced SimpleBlock
packets. Lacing, BlockGroup, track compression and track encryption are rejected.
Tags, attachments, chapters and seek indexes are not preserved by reconstruction.
