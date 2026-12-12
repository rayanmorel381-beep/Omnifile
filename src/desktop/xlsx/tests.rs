use super::{read, value::object, write};
use crate::{core::omni::value::OmniValue as V, desktop::zip::write_stored_zip};

fn s(text: &str) -> V {
    V::String(text.to_owned())
}
fn workbook(sheets: Vec<V>) -> V {
    object([("sheets", V::Array(sheets))])
}
fn sheet(name: &str, rows: Vec<Vec<V>>) -> V {
    object([
        ("name", s(name)),
        ("rows", V::Array(rows.into_iter().map(V::Array).collect())),
    ])
}

fn sample() -> V {
    workbook(vec![
        sheet(
            "Première",
            vec![
                vec![
                    s(" z \r\n\tΩ &_x0001_\u{1} 😀 "),
                    V::Null,
                    V::Integer(42),
                    V::Bool(true),
                    V::Float(1.0),
                ],
                vec![object([("formula", s("C1*2")), ("value", V::Integer(84))])],
            ],
        ),
        sheet(
            "Seconde",
            vec![vec![s("0123")], vec![], vec![V::Float(-1.25)]],
        ),
    ])
}

#[test]
fn round_trips_multisheet_workbook_with_formula_and_text() {
    let source = sample();
    let data = write(&source).unwrap();
    assert_eq!(read(&data).unwrap(), source);
    if let Some(dir) = std::env::var_os("OMNI_XLSX_VERIFY_DIR") {
        std::fs::write(std::path::Path::new(&dir).join("from_codec.xlsx"), data).unwrap();
    }
}

fn external_package(sheet_xml: &str) -> Vec<u8> {
    let types = br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Override PartName="/book/model.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/></Types>"#;
    let rels = br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="main" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="book/model.xml"/></Relationships>"#;
    let book = br#"<x:workbook xmlns:x="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:o="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><x:sheets><x:sheet name="Premier" sheetId="2" o:id="datas"/></x:sheets></x:workbook>"#;
    let book_rels = br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="datas" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="../sheets/data.xml"/><Relationship Id="strings" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="strings.xml"/></Relationships>"#;
    let strings = br#"<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><si><r><t xml:space="preserve">  a </t></r><r><t>&amp;b&#10;</t></r><rPh><t>ignored</t></rPh></si></sst>"#;
    let mut worksheet = String::from(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>"#,
    );
    worksheet.push_str(sheet_xml);
    worksheet.push_str("</sheetData></worksheet>");
    write_stored_zip(&[
        ("[Content_Types].xml", types),
        ("_rels/.rels", rels),
        ("book/model.xml", book),
        ("book/_rels/model.xml.rels", book_rels),
        ("book/strings.xml", strings),
        ("sheets/data.xml", worksheet.as_bytes()),
    ])
    .unwrap()
}

#[test]
fn reads_shared_strings_sparse_addresses_and_relationships() {
    let zip = external_package(
        r#"<row r="2"><c r="B2" t="s"><v>0</v></c><c r="D2"><f>1+2</f><v>3</v></c></row>"#,
    );
    assert_eq!(
        read(&zip).unwrap(),
        workbook(vec![sheet(
            "Premier",
            vec![
                vec![],
                vec![
                    V::Null,
                    s("  a &b\n"),
                    V::Null,
                    object([("formula", s("1+2")), ("value", V::Integer(3))])
                ],
            ]
        )])
    );
}

#[test]
fn rejects_sparse_expansion_and_bad_addresses() {
    for case in [
        r#"<row r="1048576"/>"#,
        r#"<row r="2"><c r="A1"><v>1</v></c></row>"#,
        r#"<row><c r="XFE1"><v>0</v></c></row>"#,
        r#"<row><c t="s"><v>2</v></c></row>"#,
    ] {
        assert!(read(&external_package(case)).is_err(), "{case}");
    }
}

#[test]
fn opens_independently_produced_workbook_when_supplied() {
    let Some(dir) = std::env::var_os("OMNI_XLSX_VERIFY_DIR") else {
        return;
    };
    let path = std::path::Path::new(&dir).join("from_libreoffice.xlsx");
    if !path.exists() {
        return;
    }
    let book = read(&std::fs::read(path).unwrap()).unwrap();
    let sheets = super::value::get(&book, "sheets")
        .unwrap()
        .as_array()
        .unwrap();
    assert_eq!(sheets.len(), 1);
    let rows = super::value::get(&sheets[0], "rows")
        .unwrap()
        .as_array()
        .unwrap();
    assert_eq!(rows[0].as_array().unwrap(), &[s("Name"), s("Count")]);
    assert_eq!(
        rows[1].as_array().unwrap(),
        &[s("Été & lune"), V::Integer(42)]
    );
}
