use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CppSymbolKind {
    Namespace,
    Class,
    Struct,
    Enum,
    Function,
    Method,
    Variable,
    Parameter,
    Type,
    Field,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CppSymbol {
    pub name: String,
    pub kind: CppSymbolKind,
    pub span: Span,
}

impl CppSymbol {
    pub fn new(name: impl Into<String>, kind: CppSymbolKind, span: Span) -> Self {
        Self {
            name: name.into(),
            kind,
            span,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CppSymbolTable {
    symbols: Vec<CppSymbol>,
}

impl CppSymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, symbol: CppSymbol) {
        self.symbols.push(symbol);
    }

    pub fn iter(&self) -> impl Iterator<Item = &CppSymbol> {
        self.symbols.iter()
    }
}
