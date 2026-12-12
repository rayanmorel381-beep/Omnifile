# CSV — Writer

[Rust source](../../../src/desktop/csv/writer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `csv` Cargo feature in the standard profile. This is a native writer helper. Use the core facade when converting across formats, and check the target format’s fidelity limits.

## `write_csv`

Generates a CSV string from headers and rows.

```
pub fn write_csv(header: &[&str], rows: &[Vec<&str>]) -> String
```

### Parameters

| Parameter | Type | Description |
|---|---|---|
| `header` | `&[&str]` | Column names |
| `rows` | `&[Vec<&str>]` | Data rows |

### Behavior

- Writes the header row followed by each data row
- Each field is processed by `write_field` which adds quotes if the field contains `,`, `"`, `\n` or `\r`
- Internal quotes are escaped by doubling (`""`)
- Fields are separated by `,`
- Each row ends with `\n`
