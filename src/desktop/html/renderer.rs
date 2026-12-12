//! HTML-specific rendering adapters.

pub fn render_md_html(source: &str) -> String {
    let mut out = String::new();
    if let Ok(doc) = crate::desktop::markdown::parse_md(source.as_bytes()) {
        crate::desktop::html::writer::render_rich_fragment(
            &mut out,
            &crate::desktop::markdown::value::to_formatted_text(doc),
        );
    } else {
        crate::desktop::html::writer::push_fragment_escaped(&mut out, source);
    }
    out
}
