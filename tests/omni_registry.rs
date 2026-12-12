use omnifile::api::{Format, convert, parse_bytes, strict_validate_bytes};

#[test]
fn all_formats_are_recognized_once() {
    assert_eq!(Format::ALL.len(), 45);
    for format in Format::ALL {
        for extension in format.extensions() {
            assert_eq!(Format::from_extension(extension), Some(format));
        }
    }
}

#[test]
fn unavailable_format_is_explicit() {
    let error = parse_bytes(Format::Aac, b"").unwrap_err().to_string();
    assert!(error.contains("aac"));
    assert!(error.contains(if cfg!(feature = "aac") {
        "not implemented"
    } else {
        "disabled"
    }));
    assert!(!Format::Aac.supports_strict_validation());
    assert!(convert(Format::Json, Format::Obj, b"{}").is_err());
}

#[cfg(feature = "pdml")]
#[test]
fn pdml_converts_through_the_shared_xml_tree() {
    let raw = br#"<pdml version="0"><packet><proto name="frame"><field name="frame.number" value="01"/></proto></packet></pdml>"#;
    let json = convert(Format::Pdml, Format::Json, raw).unwrap();
    let back = convert(Format::Json, Format::Pdml, &json).unwrap();
    strict_validate_bytes(Format::Pdml, &back).unwrap();
    assert_eq!(
        parse_bytes(Format::Pdml, raw),
        parse_bytes(Format::Pdml, &back)
    );
    assert!(convert(Format::Json, Format::Pdml, b"{}").is_err());
}
