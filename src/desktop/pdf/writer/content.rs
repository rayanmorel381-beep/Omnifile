use crate::desktop::pdf::content::from_paint;
use crate::desktop::pdf::{
    layout::page::Paint,
    value::{PdfContent, PdfTextRun},
};
use std::fmt::Write;

pub(super) fn page_stream(page: Vec<Paint>) -> String {
    let mut out = String::new();
    for command in from_paint(page) {
        match command {
            PdfContent::Text(run) => {
                let PdfTextRun {
                    font,
                    size,
                    x,
                    y,
                    color,
                    encoded,
                    ..
                } = run;
                write!(
                    out,
                    "BT /{} {size:.2} Tf {} {} {} rg 1 0 0 1 {x:.2} {y:.2} Tm <",
                    font.resource, color.red, color.green, color.blue
                )
                .unwrap();
                for byte in encoded {
                    write!(out, "{byte:02X}").unwrap();
                }
                out.push_str("> Tj ET\n");
            }
            PdfContent::Rectangle {
                x,
                y,
                width,
                height,
                color,
            } => {
                writeln!(
                    out,
                    "q {} {} {} rg {x:.2} {y:.2} {width:.2} {height:.2} re f Q",
                    color.red, color.green, color.blue
                )
                .unwrap();
            }
            PdfContent::Image(image) => {
                let [w, _, _, h, x, y] = image.matrix;
                writeln!(
                    out,
                    "q {w:.2} 0 0 {h:.2} {x:.2} {y:.2} cm /{} Do Q",
                    image.resource
                )
                .unwrap();
            }
        }
    }
    out
}
