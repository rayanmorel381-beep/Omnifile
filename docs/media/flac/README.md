# FLAC

The native decoder reads interleaved integer PCM from a native, fixed-
configuration FLAC stream. It handles constant, verbatim, fixed predictor
and LPC subframes, Rice residuals, wasted bits and stereo decorrelation.
Frame CRCs and the declared PCM count are checked. STREAMINFO remains
available through inspect_flac without decoding the audio.

The writer emits valid lossless constant or verbatim subframes; it does not
optimize predictor/compression levels or compute the optional PCM MD5.
Container metadata and album art are not re-emitted. The native codec
supports 4–32 bit samples and up to eight channels.

The shared byte API supports FLAC ↔ WAV for mono or stereo 8/16/24/32-bit PCM,
and FLAC ↔ JSON for up to 96,000 interleaved samples. These routes preserve
the samples, not the original compressed byte stream.

[RFC 9639](https://www.rfc-editor.org/rfc/rfc9639.html)
· [Decoder](../../../src/media/flac/decode.rs) · [Writer](../../../src/media/flac/writer.rs)

## Implementation modules

- [Parser](parser.md)
- [Decoder](decoder.md)
- [Writer](writer.md)

[Related tests](../../../tests/flac_codec.rs).
