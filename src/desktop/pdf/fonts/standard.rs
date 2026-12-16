use super::registry::FontRegistry;

pub(crate) fn standard_registry() -> FontRegistry {
    let mut registry = FontRegistry::default();
    for (name, family, bold, italic) in [
        ("F1", "Helvetica", false, false),
        ("F2", "Helvetica-Bold", true, false),
        ("F3", "Helvetica-Oblique", false, true),
        ("F4", "Courier", false, false),
    ] {
        registry.register(super::type1::resource(name, family, bold, italic));
    }
    registry.register(super::type3::resource("F6", "OmniType3"));
    registry.register(super::truetype::resource(
        "F7",
        "OmniTrueType",
        false,
        false,
    ));
    registry.register(super::type0::resource("F8", "OmniType0"));
    registry
}
