# AIFF

The native reader and writer support ordinary AIFF signed integer PCM at
8, 16, 24 or 32 bits and integer sample rates. The reader honors SSND
offsets and IFF chunk padding; normalized output does not retain ancillary
metadata. Compressed AIFF-C files are not supported.

Use the shared conversion API for AIFF ↔ WAV in mono or stereo. Byte order
and the 8-bit signedness difference are converted without quantization.

[Apple Sound Manager documentation](https://developer.apple.com/library/archive/documentation/mac/pdf/Sound/Sound_Manager.pdf)
· [Parser](../../../src/media/aiff/parser.rs) · [Writer](../../../src/media/aiff/writer.rs)

## API and exchange

Use `api::{parse_aiff, write_aiff, Aiff}` for native byte I/O and
`api::convert` for AIFF ↔ WAV or AIFF ↔ JSON. The shared AIFF JSON value
contains `audio_format` (`aiff-pcm`), `channels`, `sample_rate`, `bits_per_sample`, and interleaved integer
`samples`. Integer PCM precision is retained for in-range samples. AIFF-C
and floating-point PCM are not supported even if the filename is recognized.

[Source](../../../src/media/aiff/mod.rs) · [Codec tests](../../../tests/aiff_codec.rs)

## Implementation modules

- [Parser](parser.md)
- [Data model](value.md)
- [Writer](writer.md)

[Related tests](../../../tests/aiff_codec.rs).
