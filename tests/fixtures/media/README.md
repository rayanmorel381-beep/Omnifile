# Synthetic media fixtures

All samples were generated from a 523 Hz sine wave (48 kHz, 0.15 s) or
FFmpeg's test pattern. The audio files use FFmpeg's AAC, libopus and
libvorbis encoders. MOV uses MPEG-4 Part 2, and WebM uses VP9 or Opus.
The small TIFF grid uses FFmpeg's RGBA testsrc; ImageMagick re-encoded
the same pixels using LZW, Zip and RLE (TIFF PackBits). These are small,
independently generated examples, not copies of third-party recordings.
Neither FFmpeg nor ImageMagick is required to run the Rust tests.
A deterministic pseudo-random RGB grid also covers big-endian multistrip LZW.
