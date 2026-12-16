# MP4

The `mp4` feature supports lossless container remuxing of self-contained,
unfragmented ISO Base Media File Format files. Omnifile parses the box tree and
validates each track's sample descriptions, timing counts, chunk mapping, and
byte extents. Writing regenerates box sizes and rebases 32-bit and 64-bit chunk
offsets. The encoded audio/video payload is preserved, not re-encoded.

In the Omni representation, `tracks` summarizes track IDs, handlers, codec
four-character codes, timing units/durations, and sample and chunk counts.
The `boxes` array is authoritative for writing; editing the `tracks` summary
does not edit the file. A box has a four-byte hexadecimal `type` plus
`children` for structural containers, `chunks` for chunk-offset tables, or
hexadecimal `data` for leaf boxes. Chunk references are pairs of zero-based
`[mdat_index, byte_within_payload]` addresses. Moving the movie box relative
to the media boxes does not invalidate these references. Changing the relative
order of multiple media boxes requires updating their indices.

The implementation accepts containers up to 64 MiB with local data
references and standard `stsd/stts/stsz/stsc/stco` or `co64` sample tables.
Fragmented streams, known protected or indexed layouts, compressed movie boxes,
and external data references are not supported. Unknown leaf boxes are
preserved as opaque data; layout-dependent private metadata is not interpreted.
This is not an audio/video decoder, encoder, or cross-codec transcoder.

References: [MP4 Registration Authority: boxes](https://mp4ra.org/registered-types/boxes)
and [Apple: using sample atoms](https://developer.apple.com/documentation/quicktime-file-format/using_sample_atoms).

## Implementation modules

- [Lexer](lexer.md)
- [Parser](parser.md)
- [Writer](writer.md)
- [Omni exchange](interchange.md)

[Related tests](../../../src/media/mp4/tests.rs).
