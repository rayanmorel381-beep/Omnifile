# ODS — Formula conversion

[Format guide](README.md) · [`formula.rs`](../../../src/desktop/ods/formula.rs)

Maps simple references, ranges and argument separators between shared formulas and
OpenFormula. Keep native spelling in `odf_formula` where translation is incomplete; a
cached result is data from the input, not a recalculation.

See also: [Reader](reader.md) · [Writer](writer.md).

## Contract in practice

**Example:** shared `SUM(A1:B2,3)` maps to `of:=SUM([.A1:.B2];3)`. The conversion
handles bracketed local references and separators outside quoted strings. If a valid
native formula cannot be represented by that subset, `odf_formula` supplies the original
canonical form on write. Neither path recalculates cells.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(super) fn read_formula( node: &Element, raw: &str, cached: OmniValue, ) -> Result<OmniValue, ConvertError>` | [formula.rs:7](../../../src/desktop/ods/formula.rs#L7) |
| `pub(super) fn write_formula(text: &str, native: Option<&str>) -> Result<String, ConvertError>` | [formula.rs:34](../../../src/desktop/ods/formula.rs#L34) |
