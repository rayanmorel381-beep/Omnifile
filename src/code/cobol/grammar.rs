use tree_sitter::Language;

pub(crate) fn language() -> Language {
    arborium_cobol::language().into()
}
