# MAO / music production

See [the roadmap](../../ComingSoon.md#music-production-mao) for planned integrations and priorities.

## What exists today

[`src/mao/`](../../src/mao/mod.rs) contains a shared project/track model and
module scaffolding for Ableton Live, FL Studio, Cubase, Logic, REAPER, MIDI,
MusicXML, presets, samples, and stems. The shared [project parser](../../src/mao/project/parser.rs)
rejects empty input and otherwise returns a default project tagged with the
selected format. The [writer](../../src/mao/project/writer.rs) emits only the
project name as UTF-8. These routines do not decode or produce real DAW project
files, MIDI or MusicXML.

MAO is not registered in `api::Format`, the CLI converter, or the Cargo
feature groups. Tracks, clip timing, automation, plug-in state and project
round-trips are not supported. Audio file support in [media](../FORMAT_SUPPORT.md)
is separate from DAW project support.
