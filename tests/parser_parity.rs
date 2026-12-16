#[cfg(feature = "json")]
use json::document::{self, Value};
#[cfg(not(feature = "pdf"))]
use omnifile::api::{self, Format};
#[cfg(feature = "csv")]
use omnifile::desktop::csv;
#[cfg(feature = "html")]
use omnifile::desktop::html;
#[cfg(feature = "json")]
use omnifile::desktop::json;
#[cfg(feature = "markdown")]
use omnifile::desktop::markdown;
#[cfg(feature = "toml")]
use omnifile::desktop::toml;
#[cfg(feature = "yaml")]
use omnifile::desktop::yaml;

#[cfg(feature = "json")]
#[test]
fn json_document_preserves_source_data() {
    let bytes = br#"{"a/b":{"g":"\uD83C\uDF0D"},"n":18446744073709551615,"m": [ 1.230e+4, true ]}"#;
    let doc: Value = document::from_reader(&bytes[..]).unwrap();
    assert_eq!(doc.pointer("/a~1b/g").unwrap(), &Value::String("🌍".into()));
    assert_eq!(doc["n"].as_u64(), Some(u64::MAX));
    assert_eq!(
        document::raw_member(bytes, "m").unwrap(),
        b"[ 1.230e+4, true ]"
    );
    assert_eq!(
        document::from_slice::<Value>(&document::to_vec_pretty(&doc).unwrap()).unwrap(),
        doc
    );
    assert_eq!(
        document::from_str::<[u64; 2]>("[0,18446744073709551615]").unwrap(),
        [0, u64::MAX]
    );
    assert!(doc.pointer("/m/01").is_none());
    assert!(document::from_str::<Value>(r#"{"a":1,"\u0061":2}"#).is_err());
    assert!(document::to_vec(&Value::Number("1 true".into())).is_err());
}

#[cfg(feature = "json")]
#[test]
fn validates_sciforge_style_schema_and_rejects_unsupported_rules() {
    let rule = document::from_str(r#"{
        "type":"object", "required":["kind","resources"], "additionalProperties":false,
        "properties":{
            "kind":{"enum":["local","remote"]},
            "resources":{"type":"array","minItems":1,"uniqueItems":true,
                "items":{"type":"string","pattern":"^[A-Za-z0-9_-]+(?:/[A-Za-z0-9_-]+)*/[A-Za-z0-9_-]+\\.csv$"}},
            "hash":{"pattern":"^[a-f0-9]{64}$"}
        },
        "if":{"properties":{"kind":{"const":"remote"}}},"then":{"required":["hash"]}
    }"#).unwrap();
    let validate = json::schema::validator_for(&rule).unwrap();
    for (input, valid) in [
        (
            r#"{"kind":"local","resources":["folder/sub/item.csv"]}"#,
            true,
        ),
        (
            r#"{"kind":"local","resources":["folder/../item.csv"]}"#,
            false,
        ),
        (
            r#"{"kind":"local","resources":["folder/file.csv","folder/file.csv"]}"#,
            false,
        ),
        (
            r#"{"kind":"remote","resources":["folder/file.csv"]}"#,
            false,
        ),
    ] {
        assert_eq!(
            validate
                .validate(&document::from_str(input).unwrap())
                .is_ok(),
            valid,
            "{input}"
        );
    }
    for invalid in [
        r#"{"$ref":"local"}"#,
        r#"{"pattern":"^a.*$"}"#,
        r#"{"minItems":-1}"#,
    ] {
        assert!(json::schema::validator_for(&document::from_str(invalid).unwrap()).is_err());
    }
}

#[cfg(feature = "yaml")]
#[test]
fn yaml_document_has_nested_data_from_block_structures() {
    let doc =
        omnifile::api::parse_yaml_document(b"items:\n  - id: 7\n  - id: 12\n    enabled: true\n")
            .unwrap();
    assert_eq!(doc.pointer("/items/0/id").unwrap().as_u64(), Some(7));
    assert_eq!(doc.pointer("/items/1/enabled").unwrap(), &Value::Bool(true));
    #[cfg(feature = "yaml")]
    assert!(yaml::document::parse(b"x: 1\nx: 2").is_err());
}

#[cfg(feature = "csv")]
#[test]
fn csv_stream_decodes_multiline_and_honors_limits() {
    let limits = csv::CsvLimits {
        max_rows: 2,
        ..csv::DEFAULT_CSV_LIMITS
    };
    let mut stream = csv::CsvParser::new(b"a,b\r\n\"x,\"\"y\"\"\nz\",\r\n").with_limits(limits);
    assert_eq!(stream.next_record().unwrap().unwrap(), ["a", "b"]);
    assert_eq!(stream.next_record().unwrap().unwrap(), ["x,\"y\"\nz", ""]);
    assert!(stream.next_record().unwrap().is_none());
    assert!(csv::parse_csv_with_limits(b"x\ny\nz", limits).is_err());
    assert_eq!(
        csv::CsvParser::new(b"\"\"").next_record().unwrap().unwrap(),
        [""]
    );
}

#[cfg(any(feature = "json", feature = "toml", feature = "markdown"))]
#[test]
fn controlled_limits() {
    #[cfg(feature = "json")]
    assert!(json::parse_json_with_max_depth(b"[[[0]]]", 1).is_err());
    #[cfg(feature = "yaml")]
    assert!(yaml::parse_yaml_with_max_depth(b"a:\n  b:\n    c: 1\n", 1).is_err());
    #[cfg(feature = "html")]
    assert!(html::parse_html_with_max_depth(b"<p><em><b>x</b></em></p>", 1).is_err());
    #[cfg(feature = "toml")]
    assert!(toml::parse_toml_with_max_depth(b"x = [[[1]]]", 1).is_err());
    #[cfg(feature = "markdown")]
    assert!(
        markdown::parse_md_with_limits(
            b"1234",
            markdown::MdLimits {
                max_line_len: 3,
                ..markdown::DEFAULT_MD_LIMITS
            }
        )
        .is_err()
    );
}

#[cfg(feature = "html")]
#[test]
fn markdown_to_html() {
    let html = omnifile::api::render_md_html("# Titre\n\n**&** [ok](https://example.com) <x>");
    assert!(html.contains("<h1>Titre</h1>"));
    assert!(html.contains("<strong>&amp;</strong>"));
    assert!(html.contains("&lt;x&gt;"));
}

#[cfg(not(feature = "pdf"))]
#[test]
fn pdf_is_not_available_without_opt_in() {
    assert!(
        api::parse_bytes(Format::Pdf, b"%PDF-1.7")
            .unwrap_err()
            .to_string()
            .contains("feature")
    );
}

#[cfg(feature = "json")]
#[test]
fn format_writers_keep_strings_and_escapes() {
    use json::JsonVal;
    let text =
        json::write_json_object(&[("a\"", JsonVal::Int(i64::MAX)), ("b", JsonVal::Raw("[1]"))]);
    let value: Value = document::from_str(&text).unwrap();
    assert_eq!(value["a\""].as_i64(), Some(i64::MAX));
}

#[cfg(feature = "yaml")]
#[test]
fn yaml_writer() {
    let text =
        yaml::write_yaml_document(&[("header", "phrase")], "items", &[vec![("key", "text")]]);
    assert_eq!(
        yaml::document::parse(text.as_bytes())
            .unwrap()
            .pointer("/items/0/key")
            .unwrap(),
        &Value::String("text".into())
    );
}

#[cfg(feature = "toml")]
#[test]
fn toml_writer() {
    let mut text = String::new();
    toml::push_toml_str(&mut text, "quoted\" key", "a\nb");
    toml::push_toml_num(&mut text, "length", "42");
    assert!(toml::validate_toml(text.as_bytes()).is_ok(), "{text}");
}

#[cfg(feature = "html")]
#[test]
fn html_writer() {
    let mut text = String::new();
    html::push_js_escaped(&mut text, "</script>");
    assert!(!text.contains('<'));
}

#[cfg(feature = "yaml")]
#[test]
fn quoted_yaml() {
    let doc = yaml::document::parse(
        b"---\n# header\n\n\"some key\": 'it''s text'\nline: \"a\\nb\"\nitems: []\n",
    )
    .unwrap();
    assert_eq!(doc["some key"].as_str(), Some("it's text"));
    assert_eq!(doc["line"].as_str(), Some("a\nb"));
    assert!(doc["items"].as_array().unwrap().is_empty());
}

#[cfg(feature = "json")]
#[test]
fn large_schema_bounds() {
    let rule = document::from_str(r#"{"type":"integer","minimum":18446744073709551615}"#).unwrap();
    let validator = json::schema::validator_for(&rule).unwrap();
    assert!(
        validator
            .validate(&document::from_str("18446744073709551614").unwrap())
            .is_err()
    );
    assert!(
        validator
            .validate(&document::from_str("18446744073709551615").unwrap())
            .is_ok()
    );
}

#[cfg(feature = "markdown")]
#[test]
fn markdown_code_block() {
    let rendered = markdown::write_md_code_block("a\n\x60\x60\x60");
    assert!(rendered.starts_with("\x60\x60\x60\x60\n"));
}
