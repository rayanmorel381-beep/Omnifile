use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JavaSymbolKind {
    Package,
    Class,
    Interface,
    Enum,
    Record,
    Method,
    Constructor,
    Field,
    Parameter,
    Variable,
    Type,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaSymbol {
    pub name: String,
    pub kind: JavaSymbolKind,
    pub span: Span,
}

impl JavaSymbol {
    pub fn new(name: impl Into<String>, kind: JavaSymbolKind, span: Span) -> Self {
        Self {
            name: name.into(),
            kind,
            span,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JavaSymbolTable {
    symbols: Vec<JavaSymbol>,
}

impl JavaSymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, symbol: JavaSymbol) {
        self.symbols.push(symbol);
    }

    pub fn iter(&self) -> impl Iterator<Item = &JavaSymbol> {
        self.symbols.iter()
    }
}
