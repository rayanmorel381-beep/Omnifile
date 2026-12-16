use super::{
    partition::SourceUnit,
    semantic::{Call, ImportBinding, Reference, SemanticModule, SemanticSymbol},
    source::Span,
    token::TokenStream,
};
use crate::core::omni::sitter::model::export::record;
use crate::core::omni::symbols::CstSemanticData;
use crate::core::omni::{ast::AstNode, symbols::SymbolKind};

pub(crate) struct GenericSymbol {
    pub(crate) name: String,
    pub(crate) kind: SymbolKind,
    pub(crate) span: Span,
}

pub struct Analysis {
    boundaries: SourceUnit,
    tokens: TokenStream,
    ast: AstNode,
    fallback_symbols: Vec<GenericSymbol>,
    symbols: Vec<SemanticSymbol>,
    references: Vec<Reference>,
    calls: Vec<Call>,
    imports: Vec<SemanticModule>,
    import_bindings: Vec<ImportBinding>,
}

impl Analysis {
    pub fn ast(&self) -> &AstNode {
        &self.ast
    }
    pub fn symbols(&self) -> &[SemanticSymbol] {
        &self.symbols
    }
    pub fn references(&self) -> &[Reference] {
        &self.references
    }
    pub fn tokens(&self) -> &TokenStream {
        &self.tokens
    }
    pub fn boundaries(&self) -> &SourceUnit {
        &self.boundaries
    }

    pub fn into_value(self) -> crate::api::OmniValue {
        super::export::Encode::encode(self)
    }

    pub(crate) fn new(
        boundaries: SourceUnit,
        tokens: TokenStream,
        mut fallback_symbols: Vec<GenericSymbol>,
        ast: AstNode,
        semantics: CstSemanticData,
    ) -> Self {
        fallback_symbols.retain(|fallback| {
            !semantics.symbols.iter().any(|symbol| {
                symbol.name() == fallback.name
                    && symbol.kind() == fallback.kind
                    && (symbol.span().intersects(fallback.span)
                        || symbol.span().contains(fallback.span)
                        || fallback.span.contains(symbol.span()))
            })
        });
        Self {
            boundaries,
            tokens,
            ast,
            fallback_symbols,
            symbols: semantics.symbols,
            references: semantics.references,
            calls: semantics.calls,
            imports: semantics.imports,
            import_bindings: semantics.import_bindings,
        }
    }
}

record!(GenericSymbol { kind, name, span });
record!(Analysis {
    ast,
    boundaries,
    calls,
    fallback_symbols,
    import_bindings,
    imports,
    references,
    symbols,
    tokens
});
