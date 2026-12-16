# STEP — Parser

[Format guide](README.md) · [`parser.rs`](../../../src/cao/step/parser.rs)

Checks the text Part 21 envelope and builds geometry from supported Cartesian points and
straight edges. This reader is bounded to 32 MiB and 250,000 points; it is not a
surface, solid or assembly interpreter.

See also: [Data model](value.md) · [Writer](writer.md).

## Contract in practice

**Model building:** the parser collects supported Cartesian coordinates keyed by entity
references, then follows supported straight-edge references into the shared mesh. The
250,000-point budget is independent of the 32 MiB input budget. The projection is not a
STEP schema validator.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn read(input: &[u8]) -> ExchangeResult<StepDocument>` | [parser.rs:10](../../../src/cao/step/parser.rs#L10) |
