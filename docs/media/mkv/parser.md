# Matroska — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/media/mkv/parser.rs) · [`ebml.rs`](../../../src/media/mkv/ebml.rs) · [`fields.rs`](../../../src/media/mkv/fields.rs)

Reads a supported EBML segment into container information, tracks and timed packets. The
field schemas decide which metadata is retained; file, element and payload budgets bound
processing.

See also: [Writer](writer.md).

## Contract in practice

**Exchange shape:** `container: "matroska"` identifies a map with `info`, `tracks` and
`packets`. A missing TimestampScale defaults to 1,000,000 ns per tick. The declared
DocType must be Matroska; support for a generic EBML envelope does not establish support
for WebM.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn parse_omni(mut input: &[u8]) -> Result<OmniValue>` | [parser.rs:23](../../../src/media/mkv/parser.rs#L23) |
| `pub(super) fn shape(context: &str) -> ConvertError` | [ebml.rs:20](../../../src/media/mkv/ebml.rs#L20) |
| `pub(super) fn vint<'a>(input: &mut &'a [u8], id: bool) -> Result<(u64, u64)>` | [ebml.rs:25](../../../src/media/mkv/ebml.rs#L25) |
| `pub(super) fn next<'a>(input: &mut &'a [u8], allow_segment_unknown: bool) -> Result<Element<'a>>` | [ebml.rs:45](../../../src/media/mkv/ebml.rs#L45) |
