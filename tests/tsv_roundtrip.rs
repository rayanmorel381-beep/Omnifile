#![cfg(feature = "tsv")]

use omnifile::api::{Format, OmniValue, convert, parse_tsv, validate_tsv, write_tsv};

#[test]
fn tsv_real_round_trip_keeps_utf8_and_empty_fields() {
    let source = "\u{feff}nom\tquantité\tcommentaire\r\nÉté\t3\t\r\n";
    let parsed = parse_tsv(source.as_bytes()).unwrap();
    let (headers, rows) = parsed.as_table().unwrap();
    assert_eq!(headers, ["nom", "quantité", "commentaire"]);
    assert_eq!(rows[0][2], OmniValue::String(String::new()));
    let output = write_tsv(&parsed).unwrap();
    assert_eq!(output, "nom\tquantité\tcommentaire\nÉté\t3\t\n");
    assert_eq!(parse_tsv(output.as_bytes()).unwrap(), parsed);
    let json = convert(Format::Tsv, Format::Json, source.as_bytes()).unwrap();
    assert!(std::str::from_utf8(&json).unwrap().contains("Été"));
}

#[test]
fn tsv_rejects_ragged_rows_duplicate_headers_and_line_breaks_in_cells() {
    assert!(validate_tsv(b"a\ta\n1\t2\n").is_err());
    assert!(validate_tsv(b"a\tb\n1\n").is_err());
    let table = OmniValue::Table {
        headers: vec!["a".into()],
        rows: vec![vec![OmniValue::String("line\nbreak".into())]],
    };
    assert!(write_tsv(&table).is_err());
}
