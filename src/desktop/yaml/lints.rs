//! Internal lint-touch helpers used to keep YAML items referenced during checks.

use super::{error, parser, value, writer};

pub(crate) fn touch_for_lints() {
    let e = error::YamlError {
        kind: error::YamlErrorKind::IoError,
        offset: 0,
    };
    let _ = e.line_column(b"\n");

    let _ = value::YamlValue::Mapping.is_mapping();
    let _ = value::YamlValue::Sequence.is_sequence();
    let _ = value::YamlValue::String("").as_str();
    let _ = value::YamlValue::Bool(true).as_bool();
    let _ = value::YamlValue::Number(1.0).as_number();

    let _ = parser::YamlParser::new(b"")
        .max_depth(parser::DEFAULT_MAX_YAML_DEPTH)
        .limits(parser::DEFAULT_YAML_LIMITS)
        .parse();
    let _vf: fn(&std::path::Path) -> Result<(), error::YamlError> = parser::validate_yaml_file;

    let y = writer::YamlNode::Mapping(vec![
        ("n", writer::YamlNode::Null),
        ("s", writer::YamlNode::Scalar("")),
        (
            "q",
            writer::YamlNode::Sequence(vec![writer::YamlNode::Scalar("x")]),
        ),
    ]);
    let _ = writer::write_yaml(&y);
}
