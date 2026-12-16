use tree_sitter::Language;

pub(crate) fn language() -> Language {
    tree_sitter_java::LANGUAGE.into()
}
