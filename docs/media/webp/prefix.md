# WebP — Prefix codes and distances

[Format guide](README.md) · [`prefix.rs`](../../../src/media/webp/prefix.rs) · [`distance.rs`](../../../src/media/webp/distance.rs) · [`coding.rs`](../../../src/media/webp/coding.rs)

Handles VP8L prefix codes and the mapping between copy distances and prior pixels. The
reader interprets coded symbols; the writer generates the coding tables used by its
lossless bitstream.

See also: [Decoder](decoder.md) · [Encoder](encoder.md).

## Contract in practice

**Literal or copy:** an encoded symbol may carry a channel value, identify a pixel in
the color cache, or express a length and a distance into already decoded pixels. A
mapped distance depends on row width; it is not always an absolute byte offset. Bound
back-references against decoded pixels.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn symbol(&self, reader: &mut Reader<'_>) -> ExchangeResult<usize>` | [prefix.rs:44](../../../src/media/webp/prefix.rs#L44) |
| `pub(super) fn read(reader: &mut Reader<'_>, alphabet: usize) -> ExchangeResult<Self>` | [prefix.rs:53](../../../src/media/webp/prefix.rs#L53) |
| `pub(super) fn expand(reader: &mut Reader<'_>, code: usize) -> ExchangeResult<usize>` | [distance.rs:128](../../../src/media/webp/distance.rs#L128) |
| `pub(super) fn scan_distance(width: usize, code: usize) -> usize` | [distance.rs:136](../../../src/media/webp/distance.rs#L136) |
