use super::{
    cst_document::{CstDocument, walk},
    grammar::{self, Analyze},
    model::{
        export,
        source::{FileId, SourceFile},
    },
    wrapper::TreeSitterParserWrapper,
};
use crate::core::omni::{
    errors::ConvertError,
    errors::{parse_error_with_context, utf8_error},
    format::{Format, unavailable},
    value::OmniValue,
};
use std::convert::Infallible;
use tree_sitter::Node;

const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_DEPTH: usize = 128;
const MAX_NODES: usize = 200_000;

fn parse(format: Format, input: &[u8]) -> Result<(CstDocument<'_>, Analyze), ConvertError> {
    let (language, analyze) =
        grammar::for_format(format).ok_or_else(|| unavailable(format, "read"))?;
    if input.len() > MAX_BYTES {
        return Err(ConvertError::structure("source code exceeds 8 MiB"));
    }
    let source = std::str::from_utf8(input).map_err(|error| utf8_error(format, input, error))?;
    let tree = TreeSitterParserWrapper::new(language)
        .and_then(|mut parser| parser.parse(source))
        .map_err(|message| parse_error_with_context(format, input, 0, message))?;
    Ok((CstDocument { tree, source }, analyze))
}

fn check(format: Format, doc: &CstDocument<'_>, depth: usize) -> Result<usize, ConvertError> {
    doc.check(depth.min(MAX_DEPTH), MAX_NODES)
        .map_err(|(offset, message)| {
            parse_error_with_context(format, doc.source.as_bytes(), offset, message)
        })
}

pub(crate) fn validate(format: Format, input: &[u8]) -> Result<(), ConvertError> {
    let (doc, _) = parse(format, input)?;
    check(format, &doc, MAX_DEPTH).map(|_| ())
}

pub(crate) fn describe(format: Format, input: &[u8]) -> Result<Vec<String>, ConvertError> {
    let (doc, _) = parse(format, input)?;
    let count = check(format, &doc, MAX_DEPTH)?;
    Ok(vec![
        format!("language={}", format.as_str()),
        format!("syntax_nodes={count}"),
    ])
}

pub fn analyze_source(
    format: Format,
    source: &SourceFile,
) -> Result<super::model::document::Analysis, ConvertError> {
    let (doc, analyze) = parse(format, source.text().as_bytes())?;
    check(format, &doc, MAX_DEPTH)?;
    Ok(analyze(source, doc.root_node()))
}

pub(crate) fn read(format: Format, input: &[u8], depth: usize) -> Result<OmniValue, ConvertError> {
    let (doc, analyze) = parse(format, input)?;
    let count = check(format, &doc, depth)?;
    let root = doc.root_node();
    let mut nodes = Vec::with_capacity(count);
    let result: Result<(), Infallible> = walk(root, |node, parent, _, field| {
        nodes.push(syntax_node(node, parent, field));
        Ok(())
    });
    let Ok(()) = result;
    let source = SourceFile::new(FileId::new(0), "", doc.source);
    Ok(export::document(
        format,
        doc.source,
        nodes,
        analyze(&source, root),
    ))
}

fn syntax_node(node: Node<'_>, parent: Option<usize>, field: Option<&str>) -> OmniValue {
    let mut entries = vec![
        ("kind".into(), OmniValue::String(node.kind().into())),
        ("named".into(), OmniValue::Bool(node.is_named())),
        (
            "start_byte".into(),
            OmniValue::Integer(node.start_byte() as i64),
        ),
        (
            "end_byte".into(),
            OmniValue::Integer(node.end_byte() as i64),
        ),
    ];
    if let Some(parent) = parent {
        entries.push(("parent".into(), OmniValue::Integer(parent as i64)));
    }
    if let Some(field) = field {
        entries.push(("field".into(), OmniValue::String(field.into())));
    }
    OmniValue::Map(entries)
}
