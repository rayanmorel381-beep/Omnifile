pub(crate) fn is_unicode_capable(kind: super::registry::FontKind) -> bool {
    matches!(
        kind,
        super::registry::FontKind::Type0 | super::registry::FontKind::TrueType
    )
}
