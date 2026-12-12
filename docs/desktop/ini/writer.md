# INI — Writer

[Rust source](../../../src/desktop/ini/writer.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `ini` Cargo feature in the standard profile. This is a native writer helper. Use the core facade when converting across formats, and check the target format’s fidelity limits.

## `write_ini`

Generates an INI string from sections and entries.

```
pub fn write_ini(sections: &[(&str, Vec<(&str, &str)>)]) -> String
```

### Parameters

| Parameter | Type | Description |
|---|---|---|
| `sections` | `&[(&str, Vec<(&str, &str)>)]` | Sections as `(name, entries)` pairs |

### Behavior

- Each section is written as `[name]\n` followed by `key = value\n` pairs
- If the section name is empty, entries are written without a header (global keys)
- Sections are separated by a blank line
- No quoting or escaping is applied to keys or values
