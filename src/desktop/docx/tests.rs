use crate::{api::OmniValue, desktop::zip::write_stored_zip};

use super::{read, write, xml::field};

fn map(items: impl IntoIterator<Item = (&'static str, OmniValue)>) -> OmniValue {
    OmniValue::Map(
        items
            .into_iter()
            .map(|(key, value)| (key.into(), value))
            .collect(),
    )
}

fn text(s: &str) -> OmniValue {
    OmniValue::String(s.into())
}

#[test]
fn round_trips_sections_text_runs_and_a_table() {
    let model = map([(
        "blocks",
        OmniValue::Array(vec![
            map([
                ("@type", text("heading")),
                ("level", OmniValue::Integer(3)),
                ("text", text(" Heading ")),
            ]),
            map([
                ("@type", text("paragraph")),
                (
                    "spans",
                    OmniValue::Array(vec![
                        map([("text", text("a\t ")), ("bold", OmniValue::Bool(true))]),
                        map([
                            ("text", text(" b\n& <😀>")),
                            ("italic", OmniValue::Bool(true)),
                        ]),
                    ]),
                ),
            ]),
            map([
                ("@type", text("table")),
                (
                    "rows",
                    OmniValue::Array(vec![OmniValue::Array(vec![text("A"), text("01")])]),
                ),
            ]),
        ]),
    )]);
    let parsed = read(&write(&model).unwrap()).unwrap();
    assert_eq!(
        field(&parsed, "text").and_then(OmniValue::as_str),
        Some(" Heading \na\t  b\n& <😀>\nA\t01")
    );
    let blocks = field(&parsed, "blocks")
        .and_then(OmniValue::as_array)
        .unwrap();
    assert_eq!(field(&blocks[0], "level"), Some(&OmniValue::Integer(3)));
    let spans = field(&blocks[1], "spans")
        .and_then(OmniValue::as_array)
        .unwrap();
    assert_eq!(field(&spans[0], "bold"), Some(&OmniValue::Bool(true)));
    assert_eq!(field(&spans[1], "italic"), Some(&OmniValue::Bool(true)));
}

#[test]
fn rejects_arbitrary_zip_and_xml_control_characters() {
    let fake = write_stored_zip(&[("word/document.xml", b"unrelated file")]).unwrap();
    assert!(read(&fake).is_err());
    assert!(write(&text("invalid\0text")).is_err());
}
