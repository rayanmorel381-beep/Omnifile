use crate::core::omni::lexer::node_text;
use crate::{
    code::rust::ast::{RustNode, RustParameter},
    core::omni::sitter::mapper_trait::CstToAstMapper,
    core::omni::sitter::model::partition::SourceUnit,
    core::omni::sitter::model::source::{FileId, SourceFile, Span},
};
use tree_sitter::Node;

pub(super) struct RustTreeSitterMapper;

impl CstToAstMapper for RustTreeSitterMapper {
    type AstOutput = RustNode;

    fn map_cst_to_ast(&self, source: &SourceFile, root: Node, file_id: FileId) -> RustNode {
        let span = Span::new(file_id, root.start_byte() as u32, root.end_byte() as u32);
        let items = root
            .children(&mut root.walk())
            .filter_map(|child| map_item(source, child))
            .collect();
        RustNode::Crate { span, items }
    }

    fn map_cst_to_source_unit(&self, source: &SourceFile, root: Node) -> SourceUnit {
        super::partitioner::from_cst(source, root)
    }
}

fn map_item(source: &SourceFile, node: Node) -> Option<RustNode> {
    match node.kind() {
        "module" | "mod_item" => map_module(source, node),
        "function_item" => map_function(source, node),
        "struct_item" => map_struct(source, node),
        "enum_item" => map_enum(source, node),
        "trait_item" => map_trait(source, node),
        "impl_item" => map_impl(source, node),
        "const_item" | "static_item" => map_let(source, node),
        "use_declaration" => map_use(source, node),
        _ => Some(RustNode::Expression {
            span: Span::new(
                source.id(),
                node.start_byte() as u32,
                node.end_byte() as u32,
            ),
            text: node_text(source, node).to_owned(),
        }),
    }
}

fn map_impl(source: &SourceFile, node: Node) -> Option<RustNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let target = node
        .child_by_field_name("type")
        .map(|value| node_text(source, value).trim().to_owned());
    let items = node
        .child_by_field_name("body")
        .map(|body| {
            body.children(&mut body.walk())
                .filter_map(|child| map_item(source, child))
                .collect()
        })
        .unwrap_or_default();
    Some(RustNode::Impl {
        span,
        target,
        items,
    })
}

fn map_module(source: &SourceFile, node: Node) -> Option<RustNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string());
    let body = node.child_by_field_name("body");
    let items = body
        .map(|b| {
            b.children(&mut b.walk())
                .filter_map(|child| map_item(source, child))
                .collect()
        })
        .unwrap_or_default();
    Some(RustNode::Module { span, name, items })
}

fn map_function(source: &SourceFile, node: Node) -> Option<RustNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string());
    let async_ = node.child_by_field_name("async").is_some();
    let unsafe_ = node.child_by_field_name("unsafe").is_some();
    let parameters = node
        .child_by_field_name("parameters")
        .map(|p| map_parameters(source, p))
        .unwrap_or_default();
    let return_type = node
        .child_by_field_name("return_type")
        .map(|n| node_text(source, n).trim().to_string())
        .filter(|s| !s.is_empty());
    let body = node
        .child_by_field_name("body")
        .map(|b| map_block(source, b))
        .map(Box::new);
    Some(RustNode::Function {
        span,
        name,
        parameters,
        return_type,
        body,
        async_,
        unsafe_,
    })
}

fn map_struct(source: &SourceFile, node: Node) -> Option<RustNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string());
    let fields = node
        .child_by_field_name("body")
        .map(|b| {
            b.children(&mut b.walk())
                .filter_map(|child| map_field(source, child))
                .collect()
        })
        .unwrap_or_default();
    Some(RustNode::Struct { span, name, fields })
}

fn map_field(source: &SourceFile, node: Node) -> Option<RustNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string())?;
    let type_name = node
        .child_by_field_name("type")
        .map(|n| node_text(source, n).trim().to_string())
        .filter(|s| !s.is_empty());
    Some(RustNode::Variable {
        span,
        name,
        type_name,
    })
}

fn map_enum(source: &SourceFile, node: Node) -> Option<RustNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string());
    let variants = node
        .child_by_field_name("body")
        .map(|body| {
            body.children(&mut body.walk())
                .filter_map(|child| map_variant(source, child))
                .collect()
        })
        .unwrap_or_default();
    Some(RustNode::Enum {
        span,
        name,
        variants,
    })
}

fn map_variant(source: &SourceFile, node: Node) -> Option<RustNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string())?;
    let fields = node
        .child_by_field_name("fields")
        .map(|f| {
            f.children(&mut f.walk())
                .filter_map(|child| map_field(source, child))
                .collect()
        })
        .unwrap_or_default();
    Some(RustNode::Struct {
        span,
        name: Some(name),
        fields,
    })
}

fn map_trait(source: &SourceFile, node: Node) -> Option<RustNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string());
    let items = node
        .child_by_field_name("body")
        .map(|body| {
            body.children(&mut body.walk())
                .filter_map(|child| map_trait_item(source, child))
                .collect()
        })
        .unwrap_or_default();
    Some(RustNode::Trait { span, name, items })
}

fn map_trait_item(source: &SourceFile, node: Node) -> Option<RustNode> {
    match node.kind() {
        "function_signature_item" => map_function_signature(source, node),
        "type_item" => map_type_item(source, node),
        _ => None,
    }
}

fn map_function_signature(source: &SourceFile, node: Node) -> Option<RustNode> {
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
    let return_type = node
        .child_by_field_name("return_type")
        .map(|n| node_text(source, n).trim().to_string())
        .filter(|s| !s.is_empty());
    Some(RustNode::Function {
        span,
        name,
        parameters,
        return_type,
        body: None,
        async_: false,
        unsafe_: false,
    })
}

fn map_type_item(source: &SourceFile, node: Node) -> Option<RustNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let name = node
        .child_by_field_name("name")
        .map(|n| node_text(source, n).to_string())?;
    Some(RustNode::Struct {
        span,
        name: Some(name),
        fields: Vec::new(),
    })
}

fn map_use(source: &SourceFile, node: Node) -> Option<RustNode> {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let path = node
        .child_by_field_name("argument")
        .map(|n| node_text(source, n).trim().to_string())
        .unwrap_or_default();
    Some(RustNode::Use { span, path })
}

fn map_parameters(source: &SourceFile, node: Node) -> Vec<RustParameter> {
    node.children(&mut node.walk())
        .filter(|c| c.kind() == "parameter")
        .map(|param| {
            let span = Span::new(
                source.id(),
                param.start_byte() as u32,
                param.end_byte() as u32,
            );
            let name = param
                .child_by_field_name("pattern")
                .and_then(|p| p.child_by_field_name("name"))
                .map(|n| node_text(source, n).to_string())
                .or_else(|| {
                    param
                        .child_by_field_name("name")
                        .map(|n| node_text(source, n).to_string())
                });
            let type_name = param
                .child_by_field_name("type")
                .map(|n| node_text(source, n).trim().to_string())
                .filter(|s| !s.is_empty());
            RustParameter {
                span,
                name,
                type_name,
            }
        })
        .collect()
}

fn map_block(source: &SourceFile, node: Node) -> RustNode {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let items = node
        .children(&mut node.walk())
        .filter_map(|child| map_statement(source, child))
        .collect();
    RustNode::Module {
        span,
        name: None,
        items,
    }
}

fn map_statement(source: &SourceFile, node: Node) -> Option<RustNode> {
    match node.kind() {
        "let_declaration" => map_let(source, node),
        "expression_statement" => {
            let expr = node.child_by_field_name("expression")?;
            Some(map_expression(source, expr))
        }
        _ => map_item(source, node),
    }
}

fn map_let(source: &SourceFile, node: Node) -> Option<RustNode> {
    let pattern = node.child_by_field_name("pattern");
    let name_node = node.child_by_field_name("name").or_else(|| {
        pattern.and_then(|value| {
            value
                .child_by_field_name("name")
                .or_else(|| (value.kind() == "identifier").then_some(value))
        })
    })?;
    let name = node_text(source, name_node).to_string();
    let type_name = node
        .child_by_field_name("type")
        .map(|n| node_text(source, n).trim().to_string())
        .filter(|s| !s.is_empty());
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    Some(RustNode::Variable {
        span,
        name,
        type_name,
    })
}

fn map_expression(source: &SourceFile, node: Node) -> RustNode {
    let span = Span::new(
        source.id(),
        node.start_byte() as u32,
        node.end_byte() as u32,
    );
    let text = node_text(source, node).trim().to_string();
    RustNode::Expression { span, text }
}
