#[cfg(feature = "json")]
#[test]
fn json_omni_preserves_signed_integers_and_reports_unrepresentable_numbers() {
    use omnifile::api::{Format, OmniValue, parse, render};
    for literal in [
        "9007199254740993",
        "9223372036854775807",
        "-9223372036854775808",
    ] {
        let value = parse(Format::Json, literal).unwrap();
        assert_eq!(render(Format::Json, &value).unwrap(), literal);
    }
    let input = r#"{"nested":[9007199254740993,-9223372036854775808]}"#;
    assert_eq!(
        render(Format::Json, &parse(Format::Json, input).unwrap()).unwrap(),
        input
    );
    let error = parse(Format::Json, "[\n  9223372036854775808\n]").unwrap_err();
    assert_eq!(error.location(), Some((2, 3)));
    assert!(parse(Format::Json, "1e309").is_err());
    let large_float = OmniValue::Float(1e20);
    assert_eq!(
        parse(Format::Json, &render(Format::Json, &large_float).unwrap()).unwrap(),
        large_float
    );
    assert_eq!(
        render(Format::Json, &OmniValue::Integer(i64::MAX)).unwrap(),
        i64::MAX.to_string()
    );
}

#[cfg(feature = "json")]
#[test]
fn json_syntax_paths_share_limits_and_decoded_keys() {
    use omnifile::{
        api::{Format, parse, strict_validate},
        desktop::json::document::{self, Value},
    };
    let duplicate = r#"{"a":1,"\u0061":2}"#;
    assert!(strict_validate(Format::Json, duplicate).is_err());
    assert!(document::from_str::<Value>(duplicate).is_err());
    assert!(parse(Format::Json, duplicate).is_ok());
    let source = br#"{"\u006d": [ 1.230e+4, true ],"n":18446744073709551615}"#;
    assert_eq!(
        document::raw_member(source, "m").unwrap(),
        b"[ 1.230e+4, true ]"
    );
    assert_eq!(
        document::from_slice::<Value>(source).unwrap()["n"].as_u64(),
        Some(u64::MAX)
    );
    let bad = br#"{"m":0,"x":[1,]}"#;
    assert!(document::raw_member(bad, "m").is_err());
    let quoted = r#"{"é":"\uD83C\uDF0D\t/"}"#;
    let value = parse(Format::Json, quoted).unwrap();
    assert_eq!(value.as_map().unwrap()[0].1.as_str(), Some("🌍\t/"));
}

#[cfg(all(feature = "ini", feature = "json"))]
#[test]
fn ini_uses_the_same_scan_for_validation_and_omni() {
    use omnifile::api::{Format, parse, render, strict_validate};
    let input = "[part] ; note\nkey=left=right\n";
    assert_eq!(
        render(Format::Json, &parse(Format::Ini, input).unwrap()).unwrap(),
        r#"{"part":{"key":"left=right"}}"#
    );
    let error = strict_validate(Format::Ini, "[part]\na=1\na=2\n").unwrap_err();
    assert_eq!(error.location().unwrap().0, 3);
}

#[cfg(all(feature = "toml", feature = "json"))]
#[test]
fn toml_multiline_array_and_unicode_escapes_survive_conversion() {
    use omnifile::api::{Format, parse, render, validate};
    let input = "ports = [\n  80, # HTTP\n  443,\n]\nlabel = \"\\u00e9\\U0001F30D\"\n";
    assert!(validate(Format::Toml, input).is_ok());
    assert_eq!(
        render(Format::Json, &parse(Format::Toml, input).unwrap()).unwrap(),
        r#"{"label":"é🌍","ports":[80,443]}"#
    );
    assert!(validate(Format::Toml, r#"label = "\uD800""#).is_err());
    assert!(validate(Format::Toml, "a=1 b=2").is_err());
}

#[cfg(all(feature = "yaml", feature = "json"))]
#[test]
fn yaml_keeps_mapping_boundaries_and_rejects_unconsumed_input() {
    use omnifile::api::{Format, parse, render, validate};
    let input = r#""a\" : b": "hello""#;
    let value = parse(Format::Yaml, input).unwrap();
    assert_eq!(
        render(Format::Json, &value).unwrap(),
        r#"{"a\" : b":"hello"}"#
    );
    let extra = "hello\nworld\n";
    assert!(validate(Format::Yaml, extra).is_err());
    assert!(parse(Format::Yaml, extra).is_err());
}

#[cfg(feature = "xml")]
#[test]
fn xml_rejects_an_extra_closing_tag_or_dangling_delimiter() {
    use omnifile::api::{Format, parse, validate};
    for text in ["<ok/></orphan>", "<ok/>\n<"] {
        assert!(validate(Format::Xml, text).is_err(), "{text}");
        assert!(parse(Format::Xml, text).is_err(), "{text}");
    }
    assert!(parse(Format::Xml, "<a/><b/>").is_ok());
}

#[cfg(feature = "html")]
#[test]
fn html_rejects_an_extra_closing_tag_and_invalid_attribute() {
    use omnifile::api::{Format, validate};
    assert!(validate(Format::Html, "<div></div></orphan>").is_err());
    let error = validate(Format::Html, "<div @bad='1'></div>").unwrap_err();
    assert!(error.to_string().contains("UnexpectedToken"), "{error}");
    assert!(validate(Format::Html, "<p data-test='2'>ok</p><br>").is_ok());
}

#[cfg(feature = "json")]
#[test]
fn json_writer_rejects_deep_documents() {
    use omnifile::{
        api::{Format, OmniValue, render},
        desktop::json::document::{self, Value},
    };
    let mut doc = Value::Null;
    let mut omni = OmniValue::Null;
    for _ in 0..150 {
        doc = Value::Array(vec![doc]);
        omni = OmniValue::Array(vec![omni]);
    }
    assert!(document::to_vec(&doc).is_err());
    assert!(render(Format::Json, &omni).is_err());
}
