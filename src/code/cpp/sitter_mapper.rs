use crate::core::omni::lexer::node_text;
use crate::{
    code::cpp::ast::{CppNode, CppParameter},
    core::omni::sitter::mapper_trait::CstToAstMapper,
    core::omni::sitter::model::partition::SourceUnit,
    core::omni::sitter::model::source::{FileId, SourceFile, Span},
};
use tree_sitter::Node;

pub(super) struct CppTreeSitterMapper;

impl CstToAstMapper for CppTreeSitterMapper {
    type AstOutput = CppNode;

    fn map_cst_to_ast(&self, source: &SourceFile, root: Node, file_id: FileId) -> CppNode {
        let span = Span::new(file_id, root.start_byte() as u32, root.end_byte() as u32);
        let declarations = root
            .children(&mut root.walk())
            .filter_map(|child| map_declaration(source, child))
            .collect();
        CppNode::TranslationUnit { span, declarations }
    }

    fn map_cst_to_source_unit(&self, source: &SourceFile, root: Node) -> SourceUnit {
        super::partitioner::from_cst(source, root)
    }
}

fn map_declaration(source: &SourceFile, node: Node) -> Option<CppNode> {
    match node.kind() {
        "namespace_definition" => map_namespace(source, node),
        "class_specifier" => map_class_or_struct(source, node, false),
        "struct_specifier" => map_class_or_struct(source, node, true),
        "function_definition" => map_function(source, node),
        "declaration" => map_variable_declaration(source, node),
        "template_declaration" => map_template_declaration(source, node),
        _ => Some(map_syntax(source, node)),
    }
}

fn map_template_declaration(source: &SourceFile, node: Node) -> Option<CppNode> {
    node.child_by_field_name("declaration")
        .and_then(|declaration| map_declaration(source, declaration))
        .or_else(|| {
            let mut cursor = node.walk();
            node.named_children(&mut cursor)
                .find(|child| child.kind() != "template_parameter_list")
                .and_then(|declaration| map_declaration(source, declaration))
        })
}

fn map_namespace(source: &SourceFile, node: Node) -> Option<CppNode> {
    let span = span_from_node(source.id(), &node);
    let name = node
        .child_by_field_name("name")
        .and_then(|n| named_child_text(source, n));
    let declarations = node
        .child_by_field_name("body")
        .map(|body| {
            body.children(&mut body.walk())
                .filter_map(|child| map_declaration(source, child))
                .collect()
        })
        .unwrap_or_default();
    Some(CppNode::Namespace {
        span,
        name,
        declarations,
    })
}

fn map_class_or_struct(source: &SourceFile, node: Node, is_struct: bool) -> Option<CppNode> {
    let span = span_from_node(source.id(), &node);
    let name = node
        .child_by_field_name("name")
        .and_then(|n| named_child_text(source, n));
    let members = node
        .child_by_field_name("body")
        .map(|body| {
            body.children(&mut body.walk())
                .filter_map(|child| map_member(source, child))
                .collect()
        })
        .unwrap_or_default();
    if is_struct {
        Some(CppNode::Struct {
            span,
            name,
            members,
        })
    } else {
        Some(CppNode::Class {
            span,
            name,
            members,
        })
    }
}

fn map_member(source: &SourceFile, node: Node) -> Option<CppNode> {
    match node.kind() {
        "function_definition" => map_function(source, node),
        "field_declaration" => map_field(source, node),
        "declaration" => map_variable_declaration(source, node),
        _ => Some(map_syntax(source, node)),
    }
}

fn map_function(source: &SourceFile, node: Node) -> Option<CppNode> {
    let span = span_from_node(source.id(), &node);
    let declarator = node.child_by_field_name("declarator")?;
    let name = declarator
        .child_by_field_name("declarator")
        .and_then(|n| named_child_text(source, n))
        .or_else(|| named_child_text(source, declarator));
    let return_type = node
        .child_by_field_name("type")
        .map(|n| node_text(source, n).trim().to_string())
        .filter(|s| !s.is_empty());
    let parameters = declarator
        .child_by_field_name("parameters")
        .map(|p| map_parameters(source, p))
        .unwrap_or_default();
    let body = node
        .child_by_field_name("body")
        .map(|b| map_block(source, b))
        .map(Box::new);
    Some(CppNode::Function {
        span,
        name,
        return_type,
        parameters,
        body,
    })
}

fn map_field(source: &SourceFile, node: Node) -> Option<CppNode> {
    let declarator = node.child_by_field_name("declarator")?;
    let name = named_child_text(source, declarator)?;
    let type_name = node
        .child_by_field_name("type")
        .map(|n| node_text(source, n).trim().to_string())
        .filter(|s| !s.is_empty());
    let span = span_from_node(source.id(), &node);
    Some(CppNode::Variable {
        span,
        name,
        type_name,
    })
}

fn map_variable_declaration(source: &SourceFile, node: Node) -> Option<CppNode> {
    let declarator = node.child_by_field_name("declarator")?;
    let name = named_child_text(source, declarator)?;
    let type_name = node
        .child_by_field_name("type")
        .map(|n| node_text(source, n).trim().to_string())
        .filter(|s| !s.is_empty());
    let span = span_from_node(source.id(), &node);
    Some(CppNode::Variable {
        span,
        name,
        type_name,
    })
}

fn map_parameters(source: &SourceFile, node: Node) -> Vec<CppParameter> {
    node.children(&mut node.walk())
        .filter(|c| c.kind() == "parameter_declaration")
        .map(|param| {
            let span = span_from_node(source.id(), &param);
            let name = param
                .child_by_field_name("declarator")
                .and_then(|n| named_child_text(source, n));
            let type_name = param
                .child_by_field_name("type")
                .map(|n| node_text(source, n).trim().to_string())
                .filter(|s| !s.is_empty());
            CppParameter {
                span,
                name,
                type_name,
            }
        })
        .collect()
}

fn map_block(source: &SourceFile, node: Node) -> CppNode {
    let span = span_from_node(source.id(), &node);
    let statements = node
        .children(&mut node.walk())
        .filter_map(|child| map_statement(source, child))
        .collect();
    CppNode::Block { span, statements }
}

fn map_statement(source: &SourceFile, node: Node) -> Option<CppNode> {
    (!node.is_missing()).then(|| map_syntax(source, node))
}

fn map_syntax(source: &SourceFile, node: Node) -> CppNode {
    let span = span_from_node(source.id(), &node);
    let mut cursor = node.walk();
    let children = node
        .named_children(&mut cursor)
        .map(|child| map_syntax(source, child))
        .collect();
    CppNode::Syntax {
        span,
        kind: node.kind().to_owned(),
        text: node_text(source, node).to_owned(),
        children,
    }
}

fn named_child_text(source: &SourceFile, node: Node) -> Option<String> {
    if node.is_named() {
        Some(node_text(source, node).to_string())
    } else {
        None
    }
}

fn span_from_node(file_id: FileId, node: &Node) -> Span {
    Span::new(file_id, node.start_byte() as u32, node.end_byte() as u32)
}
