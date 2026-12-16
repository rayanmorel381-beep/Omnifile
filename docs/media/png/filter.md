# PNG — Scanline filters

[Format guide](README.md) · [`filter.rs`](../../../src/media/png/filter.rs)

Computes predictions for the five PNG scanline filters from the left, above and
upper-left bytes. The decoder reverses the filter with already recovered bytes; the
writer uses the same predictions to score candidate filters.

See also: [Parser](parser.md) · [Writer](writer.md).

## Contract in practice

**Example:** with Sub and the same-channel byte to the left equal to 100, raw byte 130
is encoded as 30; the decoder adds 100 back using wrapping byte arithmetic. Filtering is
across row bytes, not a per-pixel image blur. The first row has no prior-row byte values
to predict from.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn predict(filter: u8, row: &[u8], up: &[u8], index: usize, bpp: usize) -> u8` | [filter.rs:3](../../../src/media/png/filter.rs#L3) |
