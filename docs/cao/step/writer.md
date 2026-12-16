# STEP — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/cao/step/writer.rs)

Returns the original STEP text from the native document. No model is regenerated from
projected points or edited JSON.

See also: [Data model](value.md) · [Parser](parser.md).

## Contract in practice

**Write contract:** `cao::step::write(&StepDocument)` emits the stored input bytes. A
JSON projection cannot serve as input to this writer. Use native copy to preserve a
source file, and shared STEP-to-JSON when the goal is to inspect the decoded subset.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub fn write(document: &StepDocument) -> ExchangeResult<Vec<u8>>` | [writer.rs:5](../../../src/cao/step/writer.rs#L5) |
