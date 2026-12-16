# WAV / WAVE

With the wav feature (part of media and full), the native codec reads and
writes ordinary little-endian RIFF/WAVE integer PCM at 8, 16, 24 or 32 bits.
It preserves the interleaved audio bytes. Normalized output does not retain
ancillary chunks; compressed WAVE, RF64 and WAVE_FORMAT_EXTENSIBLE are not supported.

The shared byte API supports WAV ↔ JSON via a PCM description whose
hexadecimal blocks preserve the audio bytes. The JSON bridge is limited to
8 MiB of PCM. Use the native API for larger files.

~~~sh
OMNIFILE_NO_BROWSER=1 cargo run --features full -- voice.wav wav json > voice.json
OMNIFILE_NO_BROWSER=1 cargo run --features full -- voice.json json wav > restored.wav
~~~

[Microsoft RIFF documentation](https://learn.microsoft.com/en-us/windows/win32/xaudio2/resource-interchange-file-format--riff-)
· [Parser](../../../src/media/wave/parser.rs) · [Writer](../../../src/media/wave/writer.rs)

## Implementation modules

- [Parser](parser.md)
- [Data model](value.md)
- [Writer](writer.md)

[Related tests](../../../tests/audio_formats.rs).
