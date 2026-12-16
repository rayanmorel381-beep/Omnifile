# DXF — Lexer

[Format guide](README.md) · [`lexer.rs`](../../../src/cao/dxf/lexer.rs)

Reads ASCII DXF as group-code/value line pairs. The parser then interprets the groups by
section and entity type; this path does not support binary DXF.

See also: [Parser](parser.md).

## Contract in practice

**Group pair example:** code `0` with value `LINE` starts a LINE entity; the lexer reads
the pairs, but only the parser determines which section contains the entity. The first
point's X/Y/Z use codes 10/20/30; the second uses 11/21/31.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn pairs(input: &str) -> Result<Vec<(&str, &str)>, DxfError>` | [lexer.rs:2](../../../src/cao/dxf/lexer.rs#L2) |
