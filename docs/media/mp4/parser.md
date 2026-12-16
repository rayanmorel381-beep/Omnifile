# MP4 — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/media/mp4/parser.rs) · [`track.rs`](../../../src/media/mp4/track.rs) · [`samples.rs`](../../../src/media/mp4/samples.rs) · [`value.rs`](../../../src/media/mp4/value.rs)

Builds a box tree, distinguishes structural containers from opaque leaf data and
resolves chunk offsets against media payloads. Track validation checks sample
descriptions, timing counts, chunk coverage and sample byte extents for supported
unfragmented files.

See also: [Writer](writer.md).

## Contract in practice

**Sample validation:** timing counts must agree with the sample count; chunk tables must
cover the samples; chunk extents must fall inside an actual local media payload. Parsing
records the payload-relative address rather than trusting a byte position after
remuxing. Fragmented files and external data references are out of scope.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn read(input: &[u8]) -> Result<Vec<Atom>, ConvertError>` | [parser.rs:7](../../../src/media/mp4/parser.rs#L7) |
| `pub(super) fn validate( table: &Atom, media: &[usize], data_references: usize, ) -> Result<(Vec<[u8; 4]>, usize, usize), ConvertError>` | [samples.rs:6](../../../src/media/mp4/samples.rs#L6) |
| `pub fn children(&self) -> &[Self]` | [value.rs:26](../../../src/media/mp4/value.rs#L26) |
| `pub fn find(&self, kind: &[u8; 4]) -> Option<&Self>` | [value.rs:33](../../../src/media/mp4/value.rs#L33) |
