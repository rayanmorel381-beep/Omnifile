//! Internal lint-touch helpers used to keep JSON items referenced during checks.

use super::{error, parser, value, writer};

pub(crate) fn touch_for_lints() {
    let e = error::JsonError {
        kind: error::JsonErrorKind::IoError,
        offset: 0,
    };
    let _ = e.line_column(b"\n");

    let _ = value::JsonValue::Object.is_object();
    let _ = value::JsonValue::Array.is_array();
    let _ = value::JsonValue::String("").as_str();
    let _ = value::JsonValue::Bool(true).as_bool();
    let _ = value::JsonValue::Number(1.0).as_number();

    let _ = parser::JsonParser::new(b"")
        .max_depth(parser::DEFAULT_MAX_DEPTH)
        .limits(parser::DEFAULT_LIMITS)
        .parse();
    let _vf: fn(&std::path::Path) -> Result<(), error::JsonError> = parser::validate_json_file;

    let json = writer::JsonNode::Object(vec![
        ("n", writer::JsonNode::Null),
        ("b", writer::JsonNode::Bool(true)),
        ("x", writer::JsonNode::Number(1.0)),
        ("s", writer::JsonNode::String("")),
        (
            "a",
            writer::JsonNode::Array(vec![writer::JsonNode::Number(2.0)]),
        ),
    ]);
    let _ = writer::write_json(&json);
}
