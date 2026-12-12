use super::{
    read,
    value::{MIME, field, field_pair, text},
    write,
    xml::{MANIFEST, OFFICE, TABLE, TEXT},
};
use crate::{
    api::OmniValue,
    desktop::zip::{Compression, ZipArchive, write_stored_zip},
};

fn map(fields: &[(&str, OmniValue)]) -> OmniValue {
    OmniValue::Map(
        fields
            .iter()
            .map(|(key, value)| field_pair(key, value.clone()))
            .collect(),
    )
}

fn row(cells: Vec<OmniValue>) -> OmniValue {
    OmniValue::Array(cells)
}

fn sheet(name: &str, rows: Vec<OmniValue>) -> OmniValue {
    map(&[("name", text(name)), ("rows", OmniValue::Array(rows))])
}

#[test]
fn workbook_roundtrip() {
    let formula = map(&[
        ("formula", text("SUM(A1:B1)+1E5")),
        ("value", OmniValue::Integer(100020)),
    ]);
    let date = map(&[("type", text("date")), ("value", text("2026-12-12"))]);
    let currency = map(&[
        ("type", text("currency")),
        ("value", OmniValue::Float(3.2)),
        ("currency", text("EUR")),
    ]);
    let value = map(&[(
        "sheets",
        OmniValue::Array(vec![
            sheet(
                "Café & thé",
                vec![
                    row(vec![
                        OmniValue::Integer(12),
                        OmniValue::Float(8.0),
                        formula,
                        OmniValue::Null,
                        text("  A\tB\n𐀀<&\r "),
                    ]),
                    row(vec![]),
                    row(vec![date, currency, OmniValue::Bool(true), text("")]),
                ],
            ),
            sheet("Voyage", Vec::new()),
        ]),
    )]);
    let bytes = write(&value).unwrap();
    let archive = ZipArchive::open(&bytes).unwrap();
    assert_eq!(archive.entries()[0].name, "mimetype");
    assert_eq!(archive.entries()[0].compression, Compression::Stored);
    let content = String::from_utf8(archive.read("content.xml", 8192).unwrap()).unwrap();
    assert!(content.contains("of:=SUM([.A1:.B1])+1E5"));
    assert_eq!(read(&bytes).unwrap(), value);
}

fn package(content: &str) -> Vec<u8> {
    let manifest = format!(
        "<m:manifest xmlns:m=\"{MANIFEST}\"><m:file-entry m:full-path=\"/\" m:media-type=\"{MIME}\"/><m:file-entry m:full-path=\"content.xml\" m:media-type=\"text/xml\"/></m:manifest>"
    );
    write_stored_zip(&[
        ("mimetype", MIME.as_bytes()),
        ("content.xml", content.as_bytes()),
        ("META-INF/manifest.xml", manifest.as_bytes()),
    ])
    .unwrap()
}

fn miniature(rows: &str) -> String {
    format!(
        "<x:document-content xmlns:x=\"{OFFICE}\" xmlns:y=\"{TABLE}\" xmlns:z=\"{TEXT}\"><x:body><x:spreadsheet><y:table y:name=\"Mini\">{rows}</y:table></x:spreadsheet></x:body></x:document-content>"
    )
}

#[test]
fn sparse_repeats_text_refs_alternative_namespaces_and_bomb_bound() {
    let xml = miniature(
        r#"<y:table-row y:number-rows-repeated="2"><y:table-cell y:number-columns-repeated="3"/><y:table-cell x:value-type="string"><z:p> a<z:s z:c="2"/>b&#x1F600;<z:tab/>c</z:p></y:table-cell></y:table-row><y:table-row y:number-rows-repeated="1000000"/>"#,
    );
    let value = read(&package(&xml)).unwrap();
    let sheets = field(&value, "sheets").unwrap().as_array().unwrap();
    let rows = field(&sheets[0], "rows").unwrap().as_array().unwrap();
    assert_eq!(
        rows,
        vec![
            row(vec![
                OmniValue::Null,
                OmniValue::Null,
                OmniValue::Null,
                text(" a  b😀\tc")
            ]);
            2
        ]
    );
    let bomb = miniature(
        r#"<y:table-row y:number-rows-repeated="10000"><y:table-cell y:number-columns-repeated="1000" x:value-type="float" x:value="1"/></y:table-row>"#,
    );
    assert!(read(&package(&bomb)).is_err());
    let dtd = format!("<!DOCTYPE x:document-content>\n{xml}");
    assert!(read(&package(&dtd)).is_err());
}

#[test]
fn optional_external_interoperability_fixture() {
    let Some(path) = std::env::var_os("OMNIFILE_ODS_FIXTURE") else {
        return;
    };
    let bytes = std::fs::read(path).unwrap();
    let value = read(&bytes).unwrap();
    let sheets = field(&value, "sheets").unwrap().as_array().unwrap();
    assert_eq!(sheets.len(), 2);
    let rows = field(&sheets[0], "rows").unwrap().as_array().unwrap();
    let cells = rows[0].as_array().unwrap();
    assert_eq!(cells[0], OmniValue::Integer(12));
    assert_eq!(field(&cells[2], "formula"), Some(&text("SUM(A1:B1)")));
    assert_eq!(field(&cells[2], "value"), Some(&OmniValue::Integer(20)));
    assert_eq!(rows[1].as_array().unwrap()[2], text("Café & thé\tx\ny"));
    let out = write(&value).unwrap();
    assert_eq!(read(&out).unwrap(), value);
    if let Some(path) = std::env::var_os("OMNIFILE_ODS_EMITTED") {
        std::fs::write(path, out).unwrap();
    }
}
