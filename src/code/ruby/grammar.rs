use tree_sitter::Language;

pub(crate) fn language() -> Language {
    tree_sitter_ruby::LANGUAGE.into()
}
