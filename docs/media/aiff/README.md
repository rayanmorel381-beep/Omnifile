# AIFF

The native reader and writer support ordinary AIFF signed integer PCM at
8, 16, 24 or 32 bits and integer sample rates. The reader honors SSND
offsets and IFF chunk padding; normalized output does not retain ancillary
metadata. Compressed AIFF-C files are not supported.

Use the shared conversion API for AIFF ↔ WAV in mono or stereo. Byte order
and the 8-bit signedness difference are converted without quantization.

[Apple Sound Manager documentation](https://developer.apple.com/library/archive/documentation/mac/pdf/Sound/Sound_Manager.pdf)
· [Parser](../../../src/media/aiff/parser.rs) · [Writer](../../../src/media/aiff/writer.rs)
