#![cfg(all(feature = "docx", feature = "odt", feature = "ods", feature = "xlsx"))]

use omnifile::{
    api::{Format, OmniValue as V, convert, format_bytes, parse_bytes, strict_validate_bytes},
    desktop::zip::ZipArchive,
};

fn text(s: &str) -> V {
    V::String(s.into())
}
fn object(fields: &[(&str, V)]) -> V {
    V::Map(
        fields
            .iter()
            .map(|(key, value)| ((*key).into(), value.clone()))
            .collect(),
    )
}
fn field<'a>(value: &'a V, name: &str) -> &'a V {
    &value
        .as_map()
        .unwrap()
        .iter()
        .find(|(key, _)| key == name)
        .unwrap()
        .1
}

#[test]
fn office_document_conversions_keep_order_and_text() {
    let source = object(&[(
        "blocks",
        V::Array(vec![
            object(&[
                ("@type", text("heading")),
                ("level", V::Integer(1)),
                ("text", text("Titre été")),
            ]),
            object(&[
                ("@type", text("paragraph")),
                ("text", text("Bonjour  & salut 😀")),
            ]),
        ]),
    )]);
    for (from, to, member) in [
        (Format::Odt, Format::Docx, "word/document.xml"),
        (Format::Docx, Format::Odt, "content.xml"),
    ] {
        let bytes = format_bytes(from, &source).unwrap();
        let exported = convert(from, to, &bytes).unwrap();
        strict_validate_bytes(to, &exported).unwrap();
        assert!(
            !ZipArchive::open(&exported)
                .unwrap()
                .read(member, 24_000)
                .unwrap()
                .is_empty()
        );
        let again = parse_bytes(to, &exported).unwrap();
        let blocks = field(&again, "blocks").as_array().unwrap();
        assert_eq!(field(&blocks[0], "text").as_str(), Some("Titre été"));
        assert_eq!(
            field(&blocks[1], "text").as_str(),
            Some("Bonjour  & salut 😀")
        );
    }
}

#[test]
fn spreadsheet_conversions_keep_sheets_types_and_cells() {
    let source = object(&[(
        "sheets",
        V::Array(vec![
            object(&[
                ("name", text("A")),
                (
                    "rows",
                    V::Array(vec![V::Array(vec![
                        text("été"),
                        V::Integer(42),
                        V::Bool(true),
                    ])]),
                ),
            ]),
            object(&[
                ("name", text("B")),
                ("rows", V::Array(vec![V::Array(vec![V::Null, text("end")])])),
            ]),
        ]),
    )]);
    for (from, to) in [(Format::Xlsx, Format::Ods), (Format::Ods, Format::Xlsx)] {
        let bytes = format_bytes(from, &source).unwrap();
        let exported = convert(from, to, &bytes).unwrap();
        let native = parse_bytes(to, &exported).unwrap();
        let sheets = field(&native, "sheets").as_array().unwrap();
        assert_eq!(sheets.len(), 2);
        let row = field(&sheets[0], "rows").as_array().unwrap()[0]
            .as_array()
            .unwrap();
        assert_eq!(row[0].as_str(), Some("été"));
        assert!(row[1].as_integer() == Some(42) || row[1].as_float() == Some(42.0));
        assert_eq!(row[2], V::Bool(true));
        let row = field(&sheets[1], "rows").as_array().unwrap()[0]
            .as_array()
            .unwrap();
        assert_eq!(row, [V::Null, text("end")]);
    }
}

#[test]
fn office_codecs_reject_incomplete_packages() {
    for fmt in [Format::Docx, Format::Odt, Format::Ods, Format::Xlsx] {
        assert!(fmt.supports_strict_validation());
        assert!(strict_validate_bytes(fmt, b"PK\x03\x04").is_err());
    }
}
