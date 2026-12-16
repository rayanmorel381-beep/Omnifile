use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JavaScriptSymbolKind {
    Variable,
    Constant,
    Function,
    Class,
    Method,
    Parameter,
    Property,
    Import,
    Export,
    Namespace,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaScriptSymbol {
    pub name: String,
    pub kind: JavaScriptSymbolKind,
    pub span: Span,
}

impl JavaScriptSymbol {
    pub fn new(name: impl Into<String>, kind: JavaScriptSymbolKind, span: Span) -> Self {
        Self {
            name: name.into(),
            kind,
            span,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JavaScriptSymbolTable {
    symbols: Vec<JavaScriptSymbol>,
}

impl JavaScriptSymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, symbol: JavaScriptSymbol) {
        self.symbols.push(symbol);
    }

    pub fn iter(&self) -> impl Iterator<Item = &JavaScriptSymbol> {
        self.symbols.iter()
    }
}
