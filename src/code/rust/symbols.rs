use crate::core::omni::sitter::model::source::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RustSymbolKind {
    Module,
    Struct,
    Enum,
    Trait,
    Impl,
    Function,
    Const,
    Static,
    Type,
    Macro,
    Variable,
    Parameter,
    Field,
    Variant,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustSymbol {
    pub name: String,
    pub kind: RustSymbolKind,
    pub span: Span,
    pub parent: Option<String>,
}

impl RustSymbol {
    pub fn new(name: impl Into<String>, kind: RustSymbolKind, span: Span) -> Self {
        Self {
            name: name.into(),
            kind,
            span,
            parent: None,
        }
    }

    pub fn with_parent(
        name: impl Into<String>,
        kind: RustSymbolKind,
        span: Span,
        parent: impl Into<String>,
    ) -> Self {
        let mut symbol = Self::new(name, kind, span);
        symbol.parent = Some(parent.into());
        symbol
    }
}

#[derive(Debug, Clone, Default)]
pub struct RustSymbolTable {
    symbols: Vec<RustSymbol>,
}

impl RustSymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, symbol: RustSymbol) {
        self.symbols.push(symbol);
    }

    pub fn iter(&self) -> impl Iterator<Item = &RustSymbol> {
        self.symbols.iter()
    }
}

impl IntoIterator for RustSymbolTable {
    type Item = RustSymbol;
    type IntoIter = std::vec::IntoIter<RustSymbol>;

    fn into_iter(self) -> Self::IntoIter {
        self.symbols.into_iter()
    }
}
