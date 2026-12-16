# PNG — Byte and pixel API

[Format guide](README.md) · [`codec.rs`](../../../src/media/png/codec.rs)

Use `decode_rgba` and `encode_rgba` for pixel conversion. The separate byte-preserving
`read` and `write` validate the PNG and return its original representation; they do not
re-encode at RGBA8.

See also: [Parser](parser.md) · [Writer](writer.md).

## Choosing an entry point

- Copy a 16-bit source PNG unchanged: `read(input)`, then save the returned bytes.
- Edit pixels: `decode_rgba(input)`, change the row-major buffer, then call
  `encode_rgba(width, height, &rgba)`. Each pixel occupies four bytes; this
  creates a new 8-bit PNG and does not preserve the source metadata.

## Contract in practice

**Buffer sizing:** the output order is row-major R, G, B, A; for 2×1 pixels pass eight
bytes, not six. Supported native dimensions are at most 32,768 on either axis and
16,777,216 pixels overall. A PNG read can still fail the independent 160 MiB input
budget even at smaller dimensions.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn read(input: &[u8]) -> ExchangeResult<Vec<u8>>` | [codec.rs:5](../../../src/media/png/codec.rs#L5) |
| `pub fn write(input: &[u8]) -> ExchangeResult<Vec<u8>>` | [codec.rs:11](../../../src/media/png/codec.rs#L11) |
| `pub fn decode_rgba(input: &[u8]) -> ExchangeResult<(u32, u32, Vec<u8>)>` | [codec.rs:16](../../../src/media/png/codec.rs#L16) |
| `pub fn encode_rgba(width: u32, height: u32, rgba: &[u8]) -> ExchangeResult<Vec<u8>>` | [codec.rs:22](../../../src/media/png/codec.rs#L22) |

## Encode and decode one RGBA pixel

```rust
use omnifile::media::png::{decode_rgba, encode_rgba, read};

let rgba = [16, 32, 48, 128];
let png = encode_rgba(1, 1, &rgba).unwrap();
assert_eq!(decode_rgba(&png).unwrap(), (1, 1, rgba.to_vec()));
assert_eq!(read(&png).unwrap(), png);
```
