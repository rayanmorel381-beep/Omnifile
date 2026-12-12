//! CSV value representation used by the format-specific parser API.

/// Format-specific CSV value markers returned by the parser.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CsvValue<'a> {
    /// Marker for a whole CSV table.
    Table,
    /// Marker for a single CSV record or row.
    Record,
    /// Borrowed contents of a single CSV field.
    Field(&'a str),
}

impl<'a> CsvValue<'a> {
    /// Returns `true` when the value represents the whole table.
    pub const fn is_table(&self) -> bool {
        matches!(self, CsvValue::Table)
    }

    /// Returns `true` when the value represents a single row.
    pub const fn is_record(&self) -> bool {
        matches!(self, CsvValue::Record)
    }

    /// Borrows the field contents when the value is `Field`.
    pub const fn as_field(&self) -> Option<&str> {
        match self {
            CsvValue::Field(v) => Some(v),
            _ => None,
        }
    }
}
