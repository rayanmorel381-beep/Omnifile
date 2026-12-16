# IGES — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/cao/iges/writer.rs)

Writes the stored source byte sequence unchanged. The native writer does not turn an
edited geometry projection into a fresh IGES model.

See also: [Data model](value.md) · [Parser](parser.md).

## Contract in practice

**Write contract:** `cao::iges::write(&IgesDocument)` returns source bytes rather than
assembling new directory and parameter records. It preserves unsupported source entity
text only because it is copying the original file, not because it parsed those entities.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn write(document: &IgesDocument) -> ExchangeResult<Vec<u8>>` | [writer.rs:5](../../../src/cao/iges/writer.rs#L5) |
