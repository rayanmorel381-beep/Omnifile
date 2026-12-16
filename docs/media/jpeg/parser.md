# JPEG — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/media/jpeg/parser.rs) · [`frame.rs`](../../../src/media/jpeg/frame.rs) · [`types.rs`](../../../src/media/jpeg/types.rs)

Walks JPEG marker segments and interprets baseline frame and scan descriptors. The
parser determines dimensions, component sampling and the table references required by
the scan; it does not apply EXIF orientation or ICC transforms.

See also: [Reader](reader.md) · [Writer](writer.md).

## Contract in practice

**Markers:** SOI starts the image; DQT and DHT supply quantization and Huffman tables;
SOF0 declares the baseline frame; DRI sets the restart interval; SOS binds scan
components to tables. Missing referenced tables and unsupported coding modes are errors,
not fallbacks to guessed tables.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn header(mut data: &[u8]) -> ExchangeResult<Header<'_>>` | [parser.rs:8](../../../src/media/jpeg/parser.rs#L8) |
| `pub(super) fn parse_frame(mut data: &[u8]) -> ExchangeResult<Frame>` | [frame.rs:7](../../../src/media/jpeg/frame.rs#L7) |
| `pub(super) fn parse_scan( mut data: &[u8], frame: &Frame, dc: &[Option<Huffman>; 2], ac: &[Option<Huffman>; 2], ) -> ExchangeResult<Vec<ScanComponent>>` | [frame.rs:62](../../../src/media/jpeg/frame.rs#L62) |
| `pub(super) fn raster_len(width: usize, height: usize) -> ExchangeResult<usize>` | [types.rs:45](../../../src/media/jpeg/types.rs#L45) |
