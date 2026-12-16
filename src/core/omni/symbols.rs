use super::lexer::node_text;
use super::sitter::{
    self,
    model::{
        semantic::{Call, ImportBinding, Reference, SemanticModule, SemanticSymbol},
        source::{SourceFile, Span},
    },
    spans::{collect_cst_nodes, lexical_scope, node_span, symbol_id},
};
use crate::core::omni::sitter::model::export::{record, variant};
use tree_sitter::Node;

#[cfg(omni_projection)]
pub(crate) type Declaration = for<'tree> fn(Node<'tree>) -> Option<(SymbolKind, Node<'tree>)>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SymbolKind {
    Module,
    Namespace,
    Class,
    Struct,
    Interface,
    Enum,
    Trait,
    Impl,
    Function,
    Method,
    Constructor,
    Variable,
    Constant,
    Static,
    Field,
    Parameter,
    Type,
    TypeAlias,
    EnumVariant,
    Macro,
    Import,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symbol {
    name: String,
    kind: SymbolKind,
    span: Span,
    declaration_span: Span,
    parent: Option<String>,
    qualified_name: Option<String>,
    public: bool,
    mutable: bool,
}

impl Symbol {
    pub fn new(name: impl Into<String>, kind: SymbolKind, span: Span) -> Self {
        Self {
            name: name.into(),
            kind,
            span,
            declaration_span: span,
            parent: None,
            qualified_name: None,
            public: false,
            mutable: false,
        }
    }
}

pub(crate) fn extract_with(
    source: &SourceFile,
    root: Node,
    classify: &impl for<'tree> Fn(Node<'tree>) -> Option<(SymbolKind, Node<'tree>)>,
) -> Vec<SemanticSymbol> {
    let mut symbols = Vec::new();
    collect_cst_nodes(root, &mut |node| {
        let Some((kind, name_node)) = classify(node) else {
            return;
        };
        let span = node_span(source, name_node);
        let name = node_text(source, name_node).to_owned();
        let mut symbol = SemanticSymbol::new(symbol_id(source, 1, span.start), name, kind, span);
        symbol.set_scope_span(lexical_scope(source, node));
        symbols.push(symbol);
    });
    symbols
}

#[derive(Debug, Clone, Default)]
pub(crate) struct CstSemanticData {
    pub symbols: Vec<SemanticSymbol>,
    pub references: Vec<Reference>,
    pub calls: Vec<Call>,
    pub imports: Vec<SemanticModule>,
    pub import_bindings: Vec<ImportBinding>,
}

#[cfg(omni_native_ast)]
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct CstSymbolExtractor;

#[cfg(omni_native_ast)]
impl CstSymbolExtractor {
    pub(crate) fn extract_all(&self, source: &SourceFile, root: Node) -> CstSemanticData {
        let symbols = sitter::declarations::extract_symbols(source, root);
        semantic_data(source, root, symbols)
    }
}

pub(crate) fn semantic_data(
    source: &SourceFile,
    root: Node,
    symbols: Vec<SemanticSymbol>,
) -> CstSemanticData {
    let references = sitter::references::extract_references(source, root, &symbols);
    CstSemanticData {
        symbols,
        references,
        calls: sitter::calls::extract_calls(source, root),
        imports: sitter::imports::extract_imports(source, root),
        import_bindings: sitter::imports::extract_import_bindings(source, root),
    }
}

record!(Symbol {
    declaration_span,
    kind,
    mutable,
    name,
    parent,
    public,
    qualified_name,
    span
});
variant!(SymbolKind {
    Module,
    Namespace,
    Class,
    Struct,
    Interface,
    Enum,
    Trait,
    Impl,
    Function,
    Method,
    Constructor,
    Variable,
    Constant,
    Static,
    Field,
    Parameter,
    Type,
    TypeAlias,
    EnumVariant,
    Macro,
    Import,
    Unknown
});
