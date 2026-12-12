# JSON — Number

[Rust source](../../../src/desktop/json/number.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `json` Cargo feature in the standard profile. This file describes one step of the format parser; use the public parser for a complete document.

## `parse_number`

Parses a JSON number from the cursor.

```
pub(crate) fn parse_number(cursor: &mut Cursor<'_>) -> Result<f64, JsonError>
```

### Parsing rules

1. Optional leading `-` sign
2. Integer part: `0` alone or `[1-9][0-9]*`
3. Optional decimal part: `.` followed by one or more digits
4. Optional exponent: `e`/`E` with optional `+`/`-` and digits
5. Result is parsed via `f64::from_str` on the accumulated byte slice
6. Returns `JsonErrorKind::InvalidNumber` on any structural violation
