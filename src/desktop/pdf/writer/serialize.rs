use super::{
    content::page_stream,
    symbols::{OBJECTS, write_font},
    text::{push_object, push_xref},
};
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
    let latin = 3 + count * 2;
    let vector = latin + 4;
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
    for (i, page) in pages.into_iter().enumerate() {
        push_object(
            &mut doc,
            &mut offsets,
            &format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox {page_box} /Contents {} 0 R \
            /Resources << /Font << /F1 {latin} 0 R /F2 {} 0 R /F3 {} 0 R /F4 {} 0 R /F5 {vector} 0 R >> \
            /XObject << {xobjects} >> >> >>",
                4 + 2 * i,
                latin + 1,
                latin + 2,
                latin + 3
            ),
        );
        stream(&mut doc, &mut offsets, "", &page_stream(page));
    }
    for font in [
        "Helvetica",
        "Helvetica-Bold",
        "Helvetica-Oblique",
        "Courier",
    ] {
        push_object(
            &mut doc,
            &mut offsets,
            &format!(
                "<< /Type /Font /Subtype /Type1 /BaseFont /{font} /Encoding /WinAnsiEncoding >>"
            ),
        );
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
