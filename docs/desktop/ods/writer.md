# ODS — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/desktop/ods/writer.rs) · [`encode.rs`](../../../src/desktop/ods/encode.rs) · [`input.rs`](../../../src/desktop/ods/input.rs)

Accepts a workbook, shared table or array of rows. Encodes supported scalars and tagged
values as ODF cells and builds an ODF ZIP package; formulas are serialized, not
evaluated.

See also: [Data model](value.md) · [Parser](parser.md).

## Contract in practice

**Inputs:** an explicit workbook supplies sheet names and ordered rows; the table form
contributes its headers as the first row; an array of rows becomes one sheet. Strings
are escaped before XML output. Typed scalars and formulas are emitted as cells, while
sheet graphics and merged layout are not reconstructed.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn write(value: &OmniValue) -> Result<Vec<u8>, ConvertError>` | [writer.rs:26](../../../src/desktop/ods/writer.rs#L26) |
| `pub(super) fn cell(value: &OmniValue, out: &mut String) -> Result<(), ConvertError>` | [encode.rs:8](../../../src/desktop/ods/encode.rs#L8) |
| `pub(super) fn attr(out: &mut String, name: &str, value: &str) -> Result<(), ConvertError>` | [encode.rs:131](../../../src/desktop/ods/encode.rs#L131) |
| `pub(super) fn visit( &self, mut emit: impl FnMut(&'a [OmniValue]) -> Result<(), ConvertError>, ) -> Result<(), ConvertError>` | [input.rs:17](../../../src/desktop/ods/input.rs#L17) |

## Keep a formula and its cached value

```rust
use omnifile::api::{convert, Format};

let model = br#"{"sheets":[{"name":"Totals","rows":[[5,7,{"formula":"A1+B1","value":12}]]}]}"#;
let ods = convert(Format::Json, Format::Ods, model).unwrap();
let json = convert(Format::Ods, Format::Json, &ods).unwrap();
assert!(String::from_utf8(json).unwrap().contains("A1+B1"));
```
