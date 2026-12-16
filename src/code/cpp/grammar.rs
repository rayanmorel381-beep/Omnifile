use tree_sitter::Language;

pub(crate) fn language() -> Language {
    tree_sitter_cpp::LANGUAGE.into()
}
