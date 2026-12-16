use crate::core::omni::lexer::node_text;
use crate::{
    code::javascript::ast::{
        JavaScriptImportSpecifier, JavaScriptNode, JavaScriptParameter, JavaScriptVariableKind,
    },
    core::omni::sitter::mapper_trait::CstToAstMapper,
    core::omni::sitter::model::partition::SourceUnit,
    core::omni::sitter::model::source::{FileId, SourceFile, Span},
};
use tree_sitter::Node;

pub(super) struct JavaScriptTreeSitterMapper;

impl CstToAstMapper for JavaScriptTreeSitterMapper {
    type AstOutput = JavaScriptNode;

    fn map_cst_to_ast(&self, source: &SourceFile, root: Node, file_id: FileId) -> JavaScriptNode {
        let span = Span::new(file_id, root.start_byte() as u32, root.end_byte() as u32);
        let statements = root
            .children(&mut root.walk())
            .filter_map(|child| map_statement(source, child))
            .collect();
        JavaScriptNode::Program { span, statements }
    }

    fn map_cst_to_source_unit(&self, source: &SourceFile, root: Node) -> SourceUnit {
        super::partitioner::from_cst(source, root)
    }
}

fn map_statement(source: &SourceFile, node: Node) -> Option<JavaScriptNode> {
    match node.kind() {
        "import_statement" => map_import(source, node),
        "export_statement" => map_export(source, node),
        "function_declaration" => map_function_declaration(source, node),
        "generator_function_declaration" => map_generator_function(source, node),
        "class_declaration" => map_class(source, node),
        "lexical_declaration" => map_lexical_declaration(source, node),
        "variable_declaration" => map_variable_declaration(source, node),
        "expression_statement" => map_expression_statement(source, node),
        _ => Some(map_generic_statement(source, node)),
    }
}

fn map_import(source: &SourceFile, node: Node) -> Option<JavaScriptNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let source_text = node
        .child_by_field_name("source")
        .map(|n| {
            node_text(source, n)
                .trim_matches(|c: char| c == '"' || c == '\'')
                .to_string()
        })
        .unwrap_or_default();
    let mut specifier_nodes = Vec::new();
    collect_import_specifiers(node, &mut specifier_nodes);
    let specifiers = specifier_nodes
        .into_iter()
        .filter_map(|specifier| map_import_specifier(source, specifier))
        .collect();
    Some(JavaScriptNode::Import {
        span,
        source: source_text,
        specifiers,
    })
}

fn map_import_specifier(source: &SourceFile, node: Node) -> Option<JavaScriptImportSpecifier> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let imported = node
        .child_by_field_name("imported")
        .or_else(|| node.child_by_field_name("name"))
        .map(|n| node_text(source, n).to_string());
    let local = node
        .child_by_field_name("local")
        .or_else(|| node.child_by_field_name("alias"))
        .or_else(|| node.child_by_field_name("name"))
        .or_else(|| (node.kind() == "identifier").then_some(node))
        .or_else(|| {
            (node.kind() == "namespace_import")
                .then(|| {
                    let mut cursor = node.walk();
                    node.named_children(&mut cursor).last()
                })
                .flatten()
        })
        .map(|n| node_text(source, n).to_string());
    Some(JavaScriptImportSpecifier {
        span,
        imported: if node.kind() == "identifier" {
            Some("default".to_owned())
        } else if node.kind() == "namespace_import" {
            Some("*".to_owned())
        } else {
            imported
        },
        local,
    })
}

fn collect_import_specifiers<'tree>(node: Node<'tree>, specifiers: &mut Vec<Node<'tree>>) {
    if node.kind() == "import_specifier"
        || node.kind() == "namespace_import"
        || node.kind() == "identifier"
            && node
                .parent()
                .is_some_and(|parent| parent.kind() == "import_clause")
    {
        specifiers.push(node);
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        collect_import_specifiers(child, specifiers);
    }
}

fn map_export(source: &SourceFile, node: Node) -> Option<JavaScriptNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let declaration = node
        .child_by_field_name("declaration")
        .and_then(|d| map_statement(source, d))
        .map(Box::new);
    Some(JavaScriptNode::Export { span, declaration })
}

fn map_function_declaration(source: &SourceFile, node: Node) -> Option<JavaScriptNode> {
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
        .map(|b| map_block(source, b))
        .map(Box::new);
    Some(JavaScriptNode::Function {
        span,
        name,
        parameters,
        body,
        async_,
        generator: false,
    })
}

fn map_generator_function(source: &SourceFile, node: Node) -> Option<JavaScriptNode> {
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
        .map(|b| map_block(source, b))
        .map(Box::new);
    Some(JavaScriptNode::Function {
        span,
        name,
        parameters,
        body,
        async_,
        generator: true,
    })
}

fn map_class(source: &SourceFile, node: Node) -> Option<JavaScriptNode> {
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
    Some(JavaScriptNode::Class {
        span,
        name,
        members,
    })
}

fn map_class_member(source: &SourceFile, node: Node) -> Option<JavaScriptNode> {
    match node.kind() {
        "method_definition" => map_method(source, node),
        "field_definition" => map_field(source, node),
        _ => Some(map_generic_statement(source, node)),
    }
}

fn map_method(source: &SourceFile, node: Node) -> Option<JavaScriptNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string());
    let async_ = node.child_by_field_name("async").is_some();
    let static_ = node.child_by_field_name("static").is_some();
    let parameters = node
        .child_by_field_name("parameters")
        .map(|p| map_parameters(source, p))
        .unwrap_or_default();
    let body = node
        .child_by_field_name("body")
        .map(|b| map_block(source, b))
        .map(Box::new);
    Some(JavaScriptNode::Method {
        span,
        name,
        parameters,
        body,
        async_,
        static_,
    })
}

fn map_field(source: &SourceFile, node: Node) -> Option<JavaScriptNode> {
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string())?;
    let kind = if node.child_by_field_name("readonly").is_some() {
        JavaScriptVariableKind::Const
    } else {
        JavaScriptVariableKind::Let
    };
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    Some(JavaScriptNode::Variable {
        span,
        name,
        kind,
        initializer: None,
    })
}

fn map_lexical_declaration(source: &SourceFile, node: Node) -> Option<JavaScriptNode> {
    let kind = if node_text(source, node).starts_with("const") {
        JavaScriptVariableKind::Const
    } else if node_text(source, node).starts_with("let") {
        JavaScriptVariableKind::Let
    } else {
        JavaScriptVariableKind::Var
    };
    let declarator = node.child_by_field_name("declarator")?;
    let name = declarator
        .child_by_field_name("name")
        .map(|value| node_text(source, value).to_string())
        .unwrap_or_default();
    let initializer = declarator
        .child_by_field_name("value")
        .map(|value| Box::new(map_expression(source, value)));
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    Some(JavaScriptNode::Variable {
        span,
        name,
        kind,
        initializer,
    })
}

fn map_variable_declaration(source: &SourceFile, node: Node) -> Option<JavaScriptNode> {
    let kind = if node_text(source, node).starts_with("var") {
        JavaScriptVariableKind::Var
    } else {
        return map_lexical_declaration(source, node);
    };
    let declarator = node.child_by_field_name("declarator")?;
    let name = declarator
        .child_by_field_name("name")
        .map(|value| node_text(source, value).to_string())
        .unwrap_or_default();
    let initializer = declarator
        .child_by_field_name("value")
        .map(|value| Box::new(map_expression(source, value)));
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    Some(JavaScriptNode::Variable {
        span,
        name,
        kind,
        initializer,
    })
}

fn map_expression_statement(source: &SourceFile, node: Node) -> Option<JavaScriptNode> {
    let expr = node.child_by_field_name("expression")?;
    Some(map_expression(source, expr))
}

fn map_expression(source: &SourceFile, node: Node) -> JavaScriptNode {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    match node.kind() {
        "arrow_function" => {
            let async_ = node.child_by_field_name("async").is_some();
            let parameters = node
                .child_by_field_name("parameters")
                .map(|p| map_parameters(source, p))
                .unwrap_or_default();
            let body = node
                .child_by_field_name("body")
                .map(|b| map_block(source, b))
                .map(Box::new);
            JavaScriptNode::ArrowFunction {
                span,
                parameters,
                body,
                async_,
            }
        }
        "call_expression" => {
            let callee = node
                .child_by_field_name("function")
                .map(|c| Box::new(map_expression(source, c)));
            let arguments = node
                .child_by_field_name("arguments")
                .map(|a| {
                    a.children(&mut a.walk())
                        .map(|arg| map_expression(source, arg))
                        .collect()
                })
                .unwrap_or_default();
            JavaScriptNode::Call {
                span,
                callee,
                arguments,
            }
        }
        _ => map_syntax(source, node),
    }
}

fn map_parameters(source: &SourceFile, node: Node) -> Vec<JavaScriptParameter> {
    node.children(&mut node.walk())
        .filter(|c| c.kind() == "formal_parameter" || c.kind() == "identifier")
        .map(|param| {
            let span = Span::new(
                source.id(),
                param.start_byte() as u32,
                param.end_byte() as u32,
            );
            let name = node_text(source, param).to_string();
            JavaScriptParameter {
                span,
                name: Some(name),
            }
        })
        .collect()
}

fn map_block(source: &SourceFile, node: Node) -> JavaScriptNode {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let statements = node
        .children(&mut node.walk())
        .filter_map(|child| map_statement(source, child))
        .collect();
    JavaScriptNode::Block { span, statements }
}

fn map_generic_statement(source: &SourceFile, node: Node) -> JavaScriptNode {
    map_syntax(source, node)
}

fn map_syntax(source: &SourceFile, node: Node) -> JavaScriptNode {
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
    JavaScriptNode::Syntax {
        span,
        kind: node.kind().to_owned(),
        text: node_text(source, node).to_owned(),
        children,
    }
}
