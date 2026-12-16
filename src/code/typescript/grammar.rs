use tree_sitter::Language;

pub(crate) fn language() -> Language {
    tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()
}

pub(crate) fn tsx() -> Language {
    tree_sitter_typescript::LANGUAGE_TSX.into()
}
