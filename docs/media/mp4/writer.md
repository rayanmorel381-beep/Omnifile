# MP4 — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/media/mp4/writer.rs) · [`codec.rs`](../../../src/media/mp4/codec.rs)

Recomputes box sizes and rebases chunk offsets from their media-payload references.
Encoded audio/video data is retained. The native byte API and the Omni writer lead to
the same container work without transcoding.

See also: [Parser](parser.md) · [Omni exchange](interchange.md).

## Contract in practice

**Rebasing:** measure the output layout → locate each `mdat` payload start → add the
chunk's stored relative offset → serialize the offset table at its supported width.
Moving `moov` does not require transcoding, but metadata that privately embeds unrelated
offsets is not interpreted.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn write(atoms: &[Atom]) -> Result<Vec<u8>, ConvertError>` | [writer.rs:5](../../../src/media/mp4/writer.rs#L5) |
| `pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>>` | [codec.rs:5](../../../src/media/mp4/codec.rs#L5) |
| `pub(crate) fn parse_omni(input: &[u8]) -> Result<V, ConvertError>` | [codec.rs:16](../../../src/media/mp4/codec.rs#L16) |
| `pub(crate) fn write_omni(value: &V) -> Result<Vec<u8>, ConvertError>` | [codec.rs:28](../../../src/media/mp4/codec.rs#L28) |
