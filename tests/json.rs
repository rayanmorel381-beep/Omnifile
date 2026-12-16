#[cfg(feature = "json")]
#[test]
fn json_roundtrip_and_disabled_formats() {
    use omnifile::api::{Format, parse, render, strict_validate};

    let text = r#"{"data":[true,null,9007199254740993]}"#;
    let value = parse(Format::Json, text).unwrap();
    assert_eq!(render(Format::Json, &value).unwrap(), text);
    strict_validate(Format::Json, text).unwrap();

    for format in [
        Format::Csv,
        Format::Html,
        Format::Markdown,
        Format::Toml,
        Format::Txt,
        Format::Yaml,
    ] {
        if !format.supports_strict_validation() {
            assert!(
                parse(format, text)
                    .unwrap_err()
                    .to_string()
                    .contains("disabled")
            );
            assert!(
                render(format, &value)
                    .unwrap_err()
                    .to_string()
                    .contains("disabled")
            );
        }
    }
}
