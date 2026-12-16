# WebP — Pixel transforms

[Format guide](README.md) · [`transform.rs`](../../../src/media/webp/transform.rs) · [`predictor.rs`](../../../src/media/webp/predictor.rs)

Reverses the supported VP8L predictors, color deltas, subtract-green and palette packing
after entropy decoding. The predictors use neighbouring pixels, rather than a
post-processing image filter.

See also: [Decoder](decoder.md).

## Contract in practice

**Order matters:** inverse transforms run in reverse declaration order, and a palette
inverse may expand packed indices to the original width. Predictors combine left, top
and neighboring samples from reconstructed pixels. Treat subtract-green and color deltas
as reversible byte arithmetic, not as color grading.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn read_all( reader: &mut Reader<'_>, mut width: usize, height: usize, ) -> ExchangeResult<(Vec<Self>, usize)>` | [transform.rs:24](../../../src/media/webp/transform.rs#L24) |
| `pub(super) fn apply(self, mut pixels: Vec<u32>, height: usize) -> ExchangeResult<Vec<u32>>` | [transform.rs:88](../../../src/media/webp/transform.rs#L88) |
| `pub(super) fn restore( pixels: &mut [u32], width: usize, height: usize, shift: u8, modes: &[u32], ) -> ExchangeResult<()>` | [predictor.rs:3](../../../src/media/webp/predictor.rs#L3) |
| `pub(super) fn add(first: u32, second: u32) -> u32` | [predictor.rs:33](../../../src/media/webp/predictor.rs#L33) |
