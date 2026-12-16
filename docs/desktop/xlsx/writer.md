# XLSX — Writer

[Format guide](README.md) · [`writer.rs`](../../../src/desktop/xlsx/writer.rs) · [`sheet_writer.rs`](../../../src/desktop/xlsx/sheet_writer.rs) · [`input.rs`](../../../src/desktop/xlsx/input.rs)

Normalizes workbook, table or row input and emits the workbook, sheet relationships and
worksheet XML. Validates coordinates and text before writing; recreating a workbook does
not recreate source styles, drawings or macros.

See also: [Data model](value.md) · [Parser](parser.md).

## Contract in practice

**Output path:** prepare workbook inputs → assign worksheet addresses → emit
names/relationships and worksheet XML → package the parts. Strings and formulas have
distinct cell representations; a string starting with an equals sign is not a request to
execute a formula. Source styles and macros do not survive rebuilding from this model.

## Entry points in the source

These declarations describe implementation boundaries. Restricted items and
items in private modules are not public API; use the route in the format guide.

| Declaration | Source |
| --- | --- |
| `pub(crate) fn write(value: &OmniValue) -> Result<Vec<u8>, ConvertError>` | [writer.rs:20](../../../src/desktop/xlsx/writer.rs#L20) |
| `pub(super) fn worksheet(sheet: &Sheet<'_>) -> Result<String, ConvertError>` | [sheet_writer.rs:10](../../../src/desktop/xlsx/sheet_writer.rs#L10) |
| `pub(super) fn sheets(value: &Value) -> Result<Vec<Sheet<'_>>, ConvertError>` | [input.rs:27](../../../src/desktop/xlsx/input.rs#L27) |

## Build and read a worksheet with a blank cell

```rust
use omnifile::api::{convert, Format};

let model = br#"{"sheets":[{"name":"Example","rows":[["left",null,"right"]]}]}"#;
let xlsx = convert(Format::Json, Format::Xlsx, model).unwrap();
let json = convert(Format::Xlsx, Format::Json, &xlsx).unwrap();
let text = String::from_utf8(json).unwrap();
assert!(text.contains("left") && text.contains("null") && text.contains("right"));
```
