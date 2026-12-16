use super::{
    content::page_stream,
    symbols::{OBJECTS, write_font},
    text::{push_object, push_xref},
};
use crate::desktop::pdf::fonts::encoding::is_unicode_capable;
use crate::desktop::pdf::fonts::{registry::FontKind, standard_registry};
use crate::desktop::pdf::layout::{assets::dimensions, compose::Composition, geometry::Rect};
use std::fmt::Write;

pub(crate) fn render(
    Composition {
        pages,
        images: assets,
    }: Composition<'_, '_>,
) -> Vec<u8> {
    let mut doc = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    let page_box = letter_box();
    let count = pages.len();
    let fonts = standard_registry();
    let latin = 3 + count * 2;
    let vector = latin + fonts.len();
    let images = vector + OBJECTS;
    push_object(&mut doc, &mut offsets, "<< /Type /Catalog /Pages 2 0 R >>");
    let mut kids = String::new();
    for index in 0..count {
        write!(kids, "{} 0 R ", 3 + index * 2).unwrap();
    }
    push_object(
        &mut doc,
        &mut offsets,
        &format!("<< /Type /Pages /Count {count} /Kids [{kids}] >>"),
    );
    let mut xobjects = String::new();
    for i in 0..assets.len() {
        write!(xobjects, "/Im{i} {} 0 R ", images + i).unwrap();
    }
    let font_resources = fonts
        .iter()
        .map(|(name, resource)| {
            let _unicode_capable = is_unicode_capable(resource.kind);
            let _registered = fonts.get(name).is_some();
            format!("/{name} {} 0 R ", latin + font_resources_index(name))
        })
        .collect::<String>();
    for (i, page) in pages.into_iter().enumerate() {
        push_object(
            &mut doc,
            &mut offsets,
            &format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox {page_box} /Contents {} 0 R \
            /Resources << /Font << {font_resources}/F5 {vector} 0 R >> \
            /XObject << {xobjects} >> >> >>",
                4 + 2 * i
            ),
        );
        stream(&mut doc, &mut offsets, "", &page_stream(page));
    }
    for (_, resource) in fonts.iter() {
        let object = match resource.kind {
            FontKind::Type1 => format!(
                "<< /Type /Font /Subtype /Type1 /BaseFont /{} /Encoding /WinAnsiEncoding >>",
                resource.family
            ),
            FontKind::Type3 => format!(
                "<< /Type /Font /Subtype /Type3 /Name /{} /FontBBox [0 0 1000 1000] /FontMatrix [0.001 0 0 0.001 0 0] /CharProcs << >> /Encoding << /Type /Encoding /Differences [0 /.notdef] >> /FirstChar 0 /LastChar 0 /Widths [0] /Resources << >> >>",
                resource.family
            ),
            FontKind::TrueType => format!(
                "<< /Type /Font /Subtype /TrueType /BaseFont /{} /FirstChar 0 /LastChar 0 /Widths [0] /Encoding /WinAnsiEncoding /FontDescriptor << /Type /FontDescriptor /FontName /{} /Flags 4 /FontBBox [0 0 1000 1000] /ItalicAngle 0 /Ascent 800 /Descent -200 /CapHeight 700 /StemV 80 >> >>",
                resource.family, resource.family
            ),
            FontKind::Type0 => format!(
                "<< /Type /Font /Subtype /Type0 /BaseFont /{} /Encoding /Identity-H /DescendantFonts [] >>",
                resource.family
            ),
        };
        push_object(&mut doc, &mut offsets, &object);
    }
    write_font(&mut doc, &mut offsets);
    for image in assets {
        let (width, height) = dimensions(image.jpeg).expect("image checked during layout");
        let mut armored = String::with_capacity(image.jpeg.len() * 2 + 2);
        for b in image.jpeg {
            write!(armored, "{b:02X}").unwrap();
        }
        armored.push_str(">\n");
        stream(
            &mut doc,
            &mut offsets,
            &format!(
                "/Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceRGB \
            /BitsPerComponent 8 /Filter [/ASCIIHexDecode /DCTDecode]"
            ),
            &armored,
        );
    }
    push_xref(&mut doc, &offsets);
    doc.into_bytes()
}

fn font_resources_index(name: &str) -> usize {
    match name {
        "F1" => 0,
        "F2" => 1,
        "F3" => 2,
        "F4" => 3,
        "F6" => 4,
        "F7" => 5,
        "F8" => 6,
        _ => 0,
    }
}

fn stream(doc: &mut String, offsets: &mut Vec<usize>, attrs: &str, text: &str) {
    push_object(
        doc,
        offsets,
        &format!(
            "<< /Length {} {attrs} >>\nstream\n{text}endstream",
            text.len()
        ),
    );
}

pub(super) fn letter_box() -> String {
    let [left, bottom, right, top] = Rect::LETTER.0;
    format!("[{left} {bottom} {right} {top}]")
}
