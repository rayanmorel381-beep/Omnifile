# MP4 — Omni exchange

[Format guide](README.md) · [`interchange.rs`](../../../src/media/mp4/interchange.rs)

The exchange object exposes `tracks` for inspection and `boxes` as the authoritative
writing model. Chunk references are pairs of zero-based media-box index and payload
offset; altering the track summary alone changes no bytes.

See also: [Parser](parser.md) · [Writer](writer.md).

## Moving metadata without transcoding

The `boxes` tree can move the movie metadata box before the media payload.
As long as the order of the media payload boxes is unchanged, references
remain valid and the writer recomputes the absolute offsets. The
[relocation test](../../../src/media/mp4/tests.rs) checks this with an
unfragmented file.

## Contract in practice

**Leaf and container contract:** box `type` is eight hex digits. Structural boxes carry
`children`; opaque leaves carry `data`; chunk tables carry `chunks`. In `[0, 100]`, zero
identifies the first media payload and 100 is a byte offset within that payload, not a
byte offset from the beginning of the file.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn encode(atom: &Atom) -> V` | [interchange.rs:7](../../../src/media/mp4/interchange.rs#L7) |
| `pub(super) fn decode(value: &V) -> Result<Vec<Atom>, ConvertError>` | [interchange.rs:30](../../../src/media/mp4/interchange.rs#L30) |
| `pub(super) fn put_movie_first(value: &mut V)` | [tests.rs:58](../../../src/media/mp4/tests.rs#L58) |
