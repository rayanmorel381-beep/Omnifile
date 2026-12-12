//! Internal lint-touch helpers used to keep CSV items referenced during checks.

use super::{error, parser, value, writer};

pub(crate) fn touch_for_lints() {
    let e = error::CsvError {
        kind: error::CsvErrorKind::IoError,
        offset: 0,
    };
    let _ = e.line_column(b"\n");

    let r = value::CsvValue::Record;
    let f = value::CsvValue::Field("");
    let _ = value::CsvValue::Table.is_table();
    let _ = r.is_record();
    let _ = f.as_field();

    let _ = parser::CsvParser::new(b"")
        .limits(parser::DEFAULT_CSV_LIMITS)
        .parse();
    let _vf: fn(&std::path::Path) -> Result<(), error::CsvError> = parser::validate_csv_file;

    let rows: Vec<Vec<String>> = Vec::new();
    let _ = writer::write_csv(&[], &rows);
}
