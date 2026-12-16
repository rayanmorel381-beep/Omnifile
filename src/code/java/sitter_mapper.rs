use crate::core::omni::lexer::node_text;
use crate::{
    code::java::ast::{JavaImport, JavaNode, JavaPackage, JavaParameter},
    core::omni::sitter::mapper_trait::CstToAstMapper,
    core::omni::sitter::model::partition::SourceUnit,
    core::omni::sitter::model::source::{FileId, SourceFile, Span},
};
use tree_sitter::Node;

pub(super) struct JavaTreeSitterMapper;

impl CstToAstMapper for JavaTreeSitterMapper {
    type AstOutput = JavaNode;

    fn map_cst_to_ast(&self, source: &SourceFile, root: Node, file_id: FileId) -> JavaNode {
        let span = Span::new(file_id, root.start_byte() as u32, root.end_byte() as u32);
        let mut package = None;
        let mut imports = Vec::new();
        let mut declarations = Vec::new();

        for child in root.children(&mut root.walk()) {
            match child.kind() {
                "package_declaration" => {
                    if let Some(p) = map_package(source, child) {
                        package = Some(p);
                    }
                }
                "import_declaration" => {
                    if let Some(imp) = map_import(source, child) {
                        imports.push(imp);
                    }
                }
                _ => {
                    if let Some(decl) = map_declaration(source, child) {
                        declarations.push(decl);
                    }
                }
            }
        }

        JavaNode::CompilationUnit {
            span,
            package,
            imports,
            declarations,
        }
    }

    fn map_cst_to_source_unit(&self, source: &SourceFile, root: Node) -> SourceUnit {
        super::partitioner::from_cst(source, root)
    }
}

fn map_package(source: &SourceFile, node: Node) -> Option<JavaPackage> {
    let name_node = node.child_by_field_name("name")?;
    let name = node_text(source, name_node).to_string();
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    Some(JavaPackage { span, name })
}

fn map_import(source: &SourceFile, node: Node) -> Option<JavaImport> {
    let name_node = node.child_by_field_name("name")?;
    let name = node_text(source, name_node).trim().to_string();
    let static_import = node.child_by_field_name("static").is_some();
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    Some(JavaImport {
        span,
        name,
        static_import,
    })
}

fn map_declaration(source: &SourceFile, node: Node) -> Option<JavaNode> {
    match node.kind() {
        "class_declaration" => map_class(source, node),
        "record_declaration" => map_class(source, node),
        "interface_declaration" => map_interface(source, node),
        "enum_declaration" => map_enum(source, node),
        "method_declaration" => map_method(source, node),
        "constructor_declaration" => map_constructor(source, node),
        "field_declaration" => map_field(source, node),
        _ => Some(map_syntax(source, node)),
    }
}

fn map_class(source: &SourceFile, node: Node) -> Option<JavaNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string());
    let members = node
        .child_by_field_name("body")
        .map(|body| {
            body.children(&mut body.walk())
                .filter_map(|child| map_class_member(source, child))
                .collect()
        })
        .unwrap_or_default();
    Some(JavaNode::Class {
        span,
        name,
        members,
    })
}

fn map_interface(source: &SourceFile, node: Node) -> Option<JavaNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string());
    let members = node
        .child_by_field_name("body")
        .map(|body| {
            body.children(&mut body.walk())
                .filter_map(|child| map_class_member(source, child))
                .collect()
        })
        .unwrap_or_default();
    Some(JavaNode::Interface {
        span,
        name,
        members,
    })
}

fn map_enum(source: &SourceFile, node: Node) -> Option<JavaNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string());
    let members = node
        .child_by_field_name("body")
        .map(|body| {
            body.children(&mut body.walk())
                .filter_map(|child| map_class_member(source, child))
                .collect()
        })
        .unwrap_or_default();
    Some(JavaNode::Enum {
        span,
        name,
        members,
    })
}

fn map_class_member(source: &SourceFile, node: Node) -> Option<JavaNode> {
    match node.kind() {
        "method_declaration" => map_method(source, node),
        "constructor_declaration" => map_constructor(source, node),
        "field_declaration" => map_field(source, node),
        "class_declaration" => map_class(source, node),
        "interface_declaration" => map_interface(source, node),
        "enum_declaration" => map_enum(source, node),
        _ => Some(map_syntax(source, node)),
    }
}

fn map_method(source: &SourceFile, node: Node) -> Option<JavaNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string());
    let return_type = node
        .child_by_field_name("type")
        .map(|n| node_text(source, n).trim().to_string())
        .filter(|s| !s.is_empty());
    let parameters = node
        .child_by_field_name("parameters")
        .map(|p| map_parameters(source, p))
        .unwrap_or_default();
    let body = node
        .child_by_field_name("body")
        .map(|b| map_block(source, b))
        .map(Box::new);
    Some(JavaNode::Method {
        span,
        name,
        return_type,
        parameters,
        body,
    })
}

fn map_constructor(source: &SourceFile, node: Node) -> Option<JavaNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string());
    let parameters = node
        .child_by_field_name("parameters")
        .map(|p| map_parameters(source, p))
        .unwrap_or_default();
    let body = node
        .child_by_field_name("body")
        .map(|b| map_block(source, b))
        .map(Box::new);
    Some(JavaNode::Constructor {
        span,
        name,
        parameters,
        body,
    })
}

fn map_field(source: &SourceFile, node: Node) -> Option<JavaNode> {
    let declarator = node.child_by_field_name("declarator")?;
    let name = node_text(source, declarator).to_string();
    let type_name = node
        .child_by_field_name("type")
        .map(|n| node_text(source, n).trim().to_string())
        .filter(|s| !s.is_empty());
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    Some(JavaNode::Field {
        span,
        name,
        type_name,
    })
}

fn map_parameters(source: &SourceFile, node: Node) -> Vec<JavaParameter> {
    node.children(&mut node.walk())
        .filter(|c| c.kind() == "formal_parameter")
        .map(|param| {
            let span = Span::new(
                source.id(),
                param.start_byte() as u32,
                param.end_byte() as u32,
            );
            let name = param
                .child_by_field_name("name")
                .map(|n| node_text(source, n).to_string());
            let type_name = param
                .child_by_field_name("type")
                .map(|n| node_text(source, n).trim().to_string())
                .filter(|s| !s.is_empty());
            JavaParameter {
                span,
                name,
                type_name,
            }
        })
        .collect()
}

fn map_block(source: &SourceFile, node: Node) -> JavaNode {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let statements = node
        .children(&mut node.walk())
        .filter_map(|child| map_statement(source, child))
        .collect();
    JavaNode::Block { span, statements }
}

fn map_statement(source: &SourceFile, node: Node) -> Option<JavaNode> {
    (!node.is_missing()).then(|| map_syntax(source, node))
}

fn map_syntax(source: &SourceFile, node: Node) -> JavaNode {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let mut cursor = node.walk();
    let children = node
        .named_children(&mut cursor)
        .map(|child| map_syntax(source, child))
        .collect();
    JavaNode::Syntax {
        span,
        kind: node.kind().to_owned(),
        text: node_text(source, node).to_owned(),
        children,
    }
}
