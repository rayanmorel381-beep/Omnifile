use omnifile::api::typed::{parse_typed, serialize_typed};
use omnifile::api::{ConvertErrorKind, Format, parse_bytes};
use omnifile::{omni_struct, omni_unit_enum};

#[derive(Debug, PartialEq)]
enum Stage {
    Ready,
}
omni_unit_enum!(Stage { Ready });

#[derive(Debug, PartialEq)]
struct Report {
    stage: Stage,
}
omni_struct!(Report { stage: Stage });

#[test]
fn public_api_and_macros_work_without_exposing_core() {
    let report = Report {
        stage: Stage::Ready,
    };
    if cfg!(feature = "json") {
        let json = serialize_typed(Format::Json, &report).unwrap();
        assert_eq!(parse_typed::<Report>(Format::Json, &json).unwrap(), report);
    } else {
        assert!(serialize_typed(Format::Json, &report).is_err());
        assert!(parse_typed::<Report>(Format::Json, "{}").is_err());
    }
    let error = parse_bytes(Format::Brep, &[]).unwrap_err();
    assert!(matches!(error.kind, ConvertErrorKind::UnsupportedFormat(_)));
}

#[cfg(all(feature = "step", feature = "png"))]
#[test]
fn geometry_and_exchange_errors_are_accessible_only_via_the_facade() {
    use omnifile::api::{ExchangeError, GeometryDocument, Unit};
    let document = GeometryDocument::default();
    assert!(document.parts.is_empty());
    assert_eq!(document.unit, Unit::Meter);
    let bytes = b"ISO-10303-21;
END-ISO-10303-21;";
    let container = omnifile::cao::step::read(bytes).unwrap();
    assert_eq!(omnifile::cao::step::write(&container).unwrap(), bytes);
    assert!(matches!(
        omnifile::media::png::read(&[]),
        Err(ExchangeError::Unsupported(_))
    ));
}

#[test]
fn rust_modules_do_not_have_both_a_file_and_same_named_directory() {
    fn check(directory: &std::path::Path) {
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                check(&path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                assert!(
                    !path.with_extension("").is_dir(),
                    "module has both a Rust file and a sibling directory: {}",
                    path.display()
                );
            }
        }
    }

    check(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
}

#[cfg(feature = "rust")]
#[test]
fn typed_analysis_preserves_file_identity() {
    use omnifile::api::source::{FileId, SourceFile, analyze_source, rust};
    let source = SourceFile::new(FileId::new(7), "sample.rs", "fn sample() {}");
    let analysis = analyze_source(Format::Rust, &source).unwrap();
    let function = analysis
        .symbols()
        .iter()
        .find(|symbol| symbol.name() == "sample")
        .unwrap();
    assert_eq!(source.slice_span(function.span()), Some("sample"));
    assert!(!analysis.tokens().is_empty());
    assert!(matches!(
        analysis.into_value(),
        omnifile::api::OmniValue::Map(..)
    ));
    let native = rust::analyze(&source);
    assert!(matches!(native.0, rust::RustNode::Crate { .. }));
    assert!(native.3.iter().any(|symbol| symbol.name == "sample"));
}

#[cfg(feature = "dxf")]
#[test]
fn dxf_lines_round_trip_without_other_codecs() {
    use omnifile::cao::dxf;
    let input = b"0
SECTION
2
ENTITIES
0
LINE
10
1
20
2
11
3
21
4
0
ENDSEC
0
EOF
";
    let geometry = dxf::read(input).unwrap();
    let encoded = dxf::write(&geometry).unwrap();
    assert_eq!(dxf::read(&encoded).unwrap(), geometry);
}
