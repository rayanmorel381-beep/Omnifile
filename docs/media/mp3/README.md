# MP3 frames

The native MP3 reader splits MPEG-1, MPEG-2 and MPEG-2.5 Layer III frame streams
and parses each frame header. The JSON exchange representation explicitly names
the frame format, retains each encoded payload, and can reconstruct the stream
with supported ID3 headers/trailers. Frame offsets and lengths are validated;
metadata bodies and optional CRC words are preserved, not certified.

This is not an MP3-to-PCM decoder or a PCM-to-MP3 encoder. In particular, do not
reorder frames to edit audio: frames can refer to an earlier bit reservoir.
Free-format MP3 and unrecognized bytes are rejected.

## Implementation modules

- [Lexer](lexer.md)
- [Parser](parser.md)
- [Writer](writer.md)
- [Omni exchange](interchange.md)

[Related tests](../../../src/media/mp3/tests.rs).
