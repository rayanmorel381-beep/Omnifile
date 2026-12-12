# Shared compression

The private [compression module](../../src/core/omni/compression/mod.rs)
contains reusable algorithms. The file format still owns framing, member
directories, checksums and other format rules.

| File | Responsibility |
|---|---|
| [compress.rs](../../src/core/omni/compression/compress.rs) | Shared encoders and compression-side primitives |
| [decompress.rs](../../src/core/omni/compression/decompress.rs) | Shared decoders and decompression-side primitives |
| [reader.rs](../../src/core/omni/compression/reader.rs) | Read-only inspection, including DEFLATE output-size accounting without materializing decoded data |

ZIP uses raw DEFLATE; PNG uses zlib framing; PDF supports a bounded set of
stream filters including Flate and RunLength. Office and 3MF use ZIP package
members. JPEG reuses DCT and Huffman primitives, WebP VP8L uses Huffman/LZ,
and FLAC uses lossless PCM coding including Rice residual decoding.
A codec can use these primitives without depending on ZIP or PDF. This module
does not add a separate feature or an archive API. See [native ZIP](../desktop/zip/README.md).
