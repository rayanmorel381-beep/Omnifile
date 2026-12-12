# CSV — Parser

[Rust source](../../../src/desktop/csv/parser.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `csv` Cargo feature in the standard profile. Use byte input and configurable parser limits. Validation and owned-tree conversion are separate operations where indicated.

## `CsvLimits`

Configurable limits for the CSV parser.

```rust
pub struct CsvLimits {
    pub max_rows: usize,
    pub max_columns: usize,
    pub max_field_len: usize,
    pub max_node_count: usize,
}
```

### Defaults (`DEFAULT_CSV_LIMITS`)

| Field | Value |
|---|---|
| `max_rows` | 1 000 000 |
| `max_columns` | 16 384 |
| `max_field_len` | 65 536 (64 KB) |
| `max_node_count` | 2 000 000 |

## `CsvParser<'a>`

CSV parser with builder-style configuration.

```rust
pub struct CsvParser<'a>
```

### Methods

| Signature | Description |
|---|---|
| `const fn new(bytes: &'a [u8]) -> Self` | Create a parser with safe defaults |
| `const fn limits(self, limits: CsvLimits) -> Self` | Override the default limits |
| `fn parse(self) -> Result<CsvValue<'a>, CsvError>` | Parse the input |
| `fn validate(self) -> Result<(), CsvError>` | Validate structure without keeping the parsed tree |

## Recommended custom configuration

There is now a single public free function, `parse_csv(bytes)`, for the default flow.
For custom limits, use one of these patterns:

```rust
let value = CsvLimits { max_rows: 32, ..DEFAULT_CSV_LIMITS }.parse(bytes)?;
```

or

```rust
let value = CsvParser::new(bytes)
    .limits(CsvLimits { max_rows: 32, ..DEFAULT_CSV_LIMITS })
    .parse()?;
```

## Public functions

| Function | Description |
|---|---|
| `parse_csv(bytes)` | Parse with default limits |
| `validate_csv(bytes)` | Fast validation only |
| `validate_csv_file(path)` | Validate a file from disk |
| `strict_validate_csv(bytes)` | Stronger checks for inconsistent column counts and invalid header rows |
| `csv_field_tags(input)` | Extract field tags from the first row |


A validated record can be read one at a time with CsvParser::next_record, including quoted multiline fields.

Use `parse_csv_with_limits(bytes, limits)` for a one-off limit override. CSV limits describe rows, columns, fields and nodes, not nesting depth.
