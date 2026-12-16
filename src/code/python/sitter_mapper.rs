use crate::core::omni::lexer::node_text;
use crate::{
    code::python::ast::{PythonImport, PythonNode, PythonParameter},
    core::omni::sitter::mapper_trait::CstToAstMapper,
    core::omni::sitter::model::partition::SourceUnit,
    core::omni::sitter::model::source::{FileId, SourceFile, Span},
};
use tree_sitter::Node;

pub(super) struct PythonTreeSitterMapper;

impl CstToAstMapper for PythonTreeSitterMapper {
    type AstOutput = PythonNode;

    fn map_cst_to_ast(&self, source: &SourceFile, root: Node, file_id: FileId) -> PythonNode {
        let span = Span::new(file_id, root.start_byte() as u32, root.end_byte() as u32);
        let statements = root
            .children(&mut root.walk())
            .filter_map(|child| map_statement(source, child))
            .collect();
        PythonNode::Module { span, statements }
    }

    fn map_cst_to_source_unit(&self, source: &SourceFile, root: Node) -> SourceUnit {
        super::partitioner::from_cst(source, root)
    }
}

fn map_statement(source: &SourceFile, node: Node) -> Option<PythonNode> {
    match node.kind() {
        "import_statement" => map_import(source, node),
        "from_import_statement" => map_from_import(source, node),
        "class_definition" => map_class(source, node),
        "function_definition" => map_function(source, node),
        "decorated_definition" => map_decorated(source, node),
        "expression_statement" => {
            let expr = node.child_by_field_name("expression")?;
            Some(map_expression(source, expr))
        }
        "assignment" => map_assignment(source, node),
        "annotated_assignment" => map_annotated_assignment(source, node),
        _ => Some(map_generic_statement(source, node)),
    }
}

fn map_import(source: &SourceFile, node: Node) -> Option<PythonNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let names = node
        .children(&mut node.walk())
        .filter(|c| c.kind() == "dotted_name" || c.kind() == "aliased_import")
        .filter_map(|n| map_import_name(source, n))
        .collect();
    Some(PythonNode::Import { span, names })
}

fn map_import_name(source: &SourceFile, node: Node) -> Option<PythonImport> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = if node.kind() == "aliased_import" {
        node.child_by_field_name("name")
            .map(|n| node_text(source, n).to_string())?
    } else {
        node_text(source, node).to_string()
    };
    let alias = if node.kind() == "aliased_import" {
        node.child_by_field_name("alias")
            .map(|n| node_text(source, n).to_string())
    } else {
        None
    };
    Some(PythonImport { span, name, alias })
}

fn map_from_import(source: &SourceFile, node: Node) -> Option<PythonNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let module = node
        .child_by_field_name("module_name")
        .map(|n| node_text(source, n).to_string())
        .unwrap_or_default();
    let names = node
        .child_by_field_name("names")
        .map(|n| {
            n.children(&mut n.walk())
                .filter_map(|child| map_import_name(source, child))
                .collect()
        })
        .unwrap_or_default();
    Some(PythonNode::FromImport {
        span,
        module,
        names,
    })
}

fn map_class(source: &SourceFile, node: Node) -> Option<PythonNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string());
    let bases = node
        .child_by_field_name("superclasses")
        .map(|b| {
            b.children(&mut b.walk())
                .filter(|c| c.kind() != "(" && c.kind() != ")" && c.kind() != ",")
                .map(|c| node_text(source, c).trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let body = node
        .child_by_field_name("body")
        .map(|b| {
            b.children(&mut b.walk())
                .filter_map(|child| map_statement(source, child))
                .collect()
        })
        .unwrap_or_default();
    Some(PythonNode::Class {
        span,
        name,
        bases,
        body,
    })
}

fn map_function(source: &SourceFile, node: Node) -> Option<PythonNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let async_ = node.child_by_field_name("async").is_some();
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string());
    let parameters = node
        .child_by_field_name("parameters")
        .map(|p| map_parameters(source, p))
        .unwrap_or_default();
    let body = node
        .child_by_field_name("body")
        .map(|b| {
            b.children(&mut b.walk())
                .filter_map(|child| map_statement(source, child))
                .collect()
        })
        .unwrap_or_default();
    Some(PythonNode::Function {
        span,
        name,
        parameters,
        body,
        async_,
    })
}

fn map_decorated(source: &SourceFile, node: Node) -> Option<PythonNode> {
    let definition = node.child_by_field_name("definition")?;
    map_function(source, definition).or_else(|| map_class(source, definition))
}

fn map_assignment(source: &SourceFile, node: Node) -> Option<PythonNode> {
    let left = node.child_by_field_name("left")?;
    let name = node_text(source, left).to_string();
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    Some(PythonNode::Variable { span, name })
}

fn map_annotated_assignment(source: &SourceFile, node: Node) -> Option<PythonNode> {
    let left = node.child_by_field_name("left")?;
    let name = node_text(source, left).to_string();
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    Some(PythonNode::Variable { span, name })
}

fn map_parameters(source: &SourceFile, node: Node) -> Vec<PythonParameter> {
    node.children(&mut node.walk())
        .filter(|c| {
            c.kind() == "parameter"
                || c.kind() == "typed_parameter"
                || c.kind() == "default_parameter"
        })
        .map(|param| {
            let span = Span::new(
                source.id(),
                param.start_byte() as u32,
                param.end_byte() as u32,
            );
            let name = if param.kind() == "default_parameter" {
                param
                    .child_by_field_name("name")
                    .or_else(|| param.child_by_field_name("pattern"))
                    .map(|n| node_text(source, n).to_string())
            } else {
                param
                    .child_by_field_name("name")
                    .or_else(|| param.child_by_field_name("pattern"))
                    .map(|n| node_text(source, n).to_string())
            };
            let type_annotation = param
                .child_by_field_name("type")
                .map(|n| node_text(source, n).trim().to_string())
                .filter(|s| !s.is_empty());
            PythonParameter {
                span,
                name,
                type_annotation,
            }
        })
        .collect()
}

fn map_expression(source: &SourceFile, node: Node) -> PythonNode {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    match node.kind() {
        "lambda" => {
            let parameters = node
                .child_by_field_name("parameters")
                .map(|p| map_parameters(source, p))
                .unwrap_or_default();
            let body = node
                .child_by_field_name("body")
                .map(|b| Box::new(map_expression(source, b)));
            PythonNode::Lambda {
                span,
                parameters,
                body,
            }
        }
        "call" => {
            let function = node
                .child_by_field_name("function")
                .map(|f| Box::new(map_expression(source, f)));
            let arguments = node
                .child_by_field_name("arguments")
                .map(|a| {
                    a.children(&mut a.walk())
                        .filter(|c| c.kind() != "(" && c.kind() != ")" && c.kind() != ",")
                        .map(|arg| map_expression(source, arg))
                        .collect()
                })
                .unwrap_or_default();
            PythonNode::Call {
                span,
                function,
                arguments,
            }
        }
        _ => {
            let text = node_text(source, node).trim().to_string();
            PythonNode::Expression { span, text }
        }
    }
}

fn map_generic_statement(source: &SourceFile, node: Node) -> PythonNode {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let text = node_text(source, node).trim().to_string();
    PythonNode::Statement { span, text }
}
