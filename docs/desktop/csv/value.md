# CSV — Value

[Rust source](../../../src/desktop/csv/value.rs) · [Feature profiles](../../FEATURES.md)

This implementation belongs to the `csv` Cargo feature in the standard profile. Native values and the core conversion model are different types.

## `CsvValue`

A lightweight, borrowed view. Table and Record are markers, not nested vectors. For decoded rows, use CsvParser::next_record; for an owned table use the core parser.

~~~rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CsvValue<'a> {
    Table,
    Record,
    Field(&'a str),
}
~~~

### Accessors

- `pub const fn is_table(&self) -> bool`
- `pub const fn is_record(&self) -> bool`
- `pub const fn as_field(&self) -> Option<&str>`
