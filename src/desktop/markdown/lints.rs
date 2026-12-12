//! Internal lint-touch helpers used to keep Markdown items referenced during checks.

use super::{error, inline, parser, value, writer};

pub(crate) fn touch_for_lints() {
    let e1 = error::MdError {
        kind: error::MdErrorKind::Eof,
        offset: 0,
    };
    let e2 = error::MdError {
        kind: error::MdErrorKind::InvalidHeading,
        offset: 0,
    };
    let e3 = error::MdError {
        kind: error::MdErrorKind::IoError,
        offset: 0,
    };
    let _ = e1.line_column(b"\n");
    let _ = e2.line_column(b"\n");
    let _ = e3.line_column(b"\n");

    let _ = inline::validate_inline("", 0);

    let doc = value::MdNode::Document { children: Vec::new() };
    let _ = doc.text_content();
    let _ = doc.metadata();
    let _ = doc.sections().next();
    let _meta = value::MdMeta {
        domains: None,
        elements: None,
        variables: None,
        extra: Vec::new(),
    };

    let _ = parser::MdParser::new(b"")
        .limits(parser::DEFAULT_MD_LIMITS)
        .max_depth(parser::DEFAULT_MAX_MD_DEPTH)
        .parse();
    let _pf: fn(&std::path::Path) -> Result<value::MdNode, error::MdError> = parser::parse_md_file;

    let _ = writer::write_md(&doc);
}
