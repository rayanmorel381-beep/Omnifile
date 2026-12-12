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
    let json = serialize_typed(Format::Json, &report).unwrap();
    assert_eq!(parse_typed::<Report>(Format::Json, &json).unwrap(), report);
    let error = parse_bytes(Format::Aac, &[]).unwrap_err();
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
