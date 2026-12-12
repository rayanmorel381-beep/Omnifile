# YAML — Scalar

[Rust source](../../../src/desktop/yaml/scalar.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `yaml` Cargo feature in the standard profile. This file describes one step of the format parser; use the public parser for a complete document.

## `parse_scalar`

Parses a YAML scalar string into a typed value.

```
pub fn parse_scalar(raw: &str, offset: usize) -> Result<YamlValue<'_>, YamlError>
```

### Type resolution order

Empty flow collections [] and {} are recognized before other scalar forms.

1. **Null**: `null`, `Null`, `NULL`, `~` → `YamlValue::Null`
2. **Boolean**: `true`/`false`, `True`/`False`, `TRUE`/`FALSE` → `YamlValue::Bool`
3. **Quoted string**: starts with `'` or `"` → `YamlValue::String` (quotes stripped via `strip_quoted`)
4. **Number**: matches `looks_like_number` → `YamlValue::Number(f64)`
5. **Plain string**: everything else → `YamlValue::String`

## `has_unsupported_feature_prefix`

Checks if a scalar line uses an unsupported YAML feature.

```
pub(crate) fn has_unsupported_feature_prefix(content: &str) -> bool
```

Rejects lines starting with: `&` (anchor), `*` (alias), `!` (tag), `|` (literal block), `>` (folded block), `[` (flow sequence), `{` (flow mapping).

## `looks_like_number`

```
fn looks_like_number(s: &str) -> bool
```

Checks the shape of the token first. The parser then attempts conversion to f64 and reports an invalid scalar if conversion fails.

## `strip_quoted`

```
fn strip_quoted(text: &str) -> Option<&str>
```

Strips matching quote characters (`'` or `"`) from both ends of a string.
