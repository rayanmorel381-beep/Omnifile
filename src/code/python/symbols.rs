use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PythonSymbolKind {
    Module,
    Class,
    Function,
    Method,
    Variable,
    Parameter,
    Import,
    Attribute,
    Type,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PythonSymbol {
    pub name: String,
    pub kind: PythonSymbolKind,
    pub span: Span,
}

impl PythonSymbol {
    pub fn new(name: impl Into<String>, kind: PythonSymbolKind, span: Span) -> Self {
        Self {
            name: name.into(),
            kind,
            span,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PythonSymbolTable {
    symbols: Vec<PythonSymbol>,
}

impl PythonSymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, symbol: PythonSymbol) {
        self.symbols.push(symbol);
    }

    pub fn iter(&self) -> impl Iterator<Item = &PythonSymbol> {
        self.symbols.iter()
    }
}
