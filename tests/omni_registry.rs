use omnifile::api::{Format, convert, parse_bytes};

#[test]
fn all_formats_are_recognized_once() {
    for format in Format::ALL {
        for extension in format.extensions() {
            assert_eq!(Format::from_extension(extension), Some(format));
        }
    }
}

#[test]
fn unavailable_format_is_explicit() {
    let error = parse_bytes(Format::Brep, b"").unwrap_err().to_string();
    assert!(error.contains("brep"));
    assert!(error.contains(if cfg!(feature = "brep") {
        "not implemented"
    } else {
        "disabled"
    }));
    assert!(!Format::Brep.supports_strict_validation());
    assert!(convert(Format::Json, Format::Obj, b"{}").is_err());
}

#[cfg(feature = "pdml")]
#[test]
fn pdml_converts_through_the_shared_xml_tree() {
    let raw = br#"<pdml version="0"><packet><proto name="frame"><field name="frame.number" value="01"/></proto></packet></pdml>"#;
    let json = convert(Format::Pdml, Format::Json, raw).unwrap();
    let back = convert(Format::Json, Format::Pdml, &json).unwrap();
    omnifile::api::strict_validate_bytes(Format::Pdml, &back).unwrap();
    assert_eq!(
        parse_bytes(Format::Pdml, raw),
        parse_bytes(Format::Pdml, &back)
    );
    assert!(convert(Format::Json, Format::Pdml, b"{}").is_err());
}

#[cfg(feature = "json")]
#[test]
fn omni_and_native_json_keep_the_same_error_position() {
    use omnifile::{api, desktop::json};

    let input = r#"{
    "x": ]
}"#;
    let native: json::JsonError = json::parse_json(input.as_bytes()).unwrap_err();
    let position = native.line_column(input.as_bytes());
    assert_eq!(position.line, 2);

    let omni = api::strict_validate(api::Format::Json, input).unwrap_err();
    let context = omni
        .context
        .expect("Omni should preserve native JSON error context");
    assert_eq!(context.format, Some("json"));
    assert_eq!(context.offset, native.offset);
    assert_eq!(
        (context.line, context.column),
        (position.line, position.column)
    );
}
