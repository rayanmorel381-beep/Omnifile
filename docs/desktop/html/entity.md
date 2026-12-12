# HTML — Entity

[Rust source](../../../src/desktop/html/entity.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `html` Cargo feature in the standard profile. This file describes one step of the format parser; use the public parser for a complete document.

## `validate_entity`

Validates an HTML entity reference starting after the `&`.

```
pub(crate) fn validate_entity(cursor: &mut Cursor<'_>) -> Result<(), HtmlError>
```

### Supported forms

| Form | Example | Description |
|---|---|---|
| Hex numeric | `&#x41;` | Hexadecimal character reference |
| Decimal numeric | `&#65;` | Decimal character reference |
| Named | `&amp;` | Named entity (terminated by `;`) |

### Validation rules

- Hex references: `&#x` followed by hex digits, terminated by `;`
- Decimal references: `&#` followed by decimal digits, terminated by `;`
- Named entities: one or more alphanumeric chars, terminated by `;`
- Returns `HtmlErrorKind::UnterminatedEntity` if `;` is missing
- Returns `HtmlErrorKind::InvalidEntity` if the body is empty or invalid
