use crate::desktop::pdf::layout::{font::Face, geometry::Point, page::Paint};
use std::fmt::Write;

pub(super) fn page_stream(page: Vec<Paint>) -> String {
    let mut out = String::new();
    for command in page {
        match command {
            Paint::Text {
                origin: Point { x, y },
                style,
                bytes,
            } => {
                let font = match style.face {
                    Face::Regular => "F1",
                    Face::Bold => "F2",
                    Face::Italic => "F3",
                    Face::Mono => "F4",
                    Face::Symbol => "F5",
                };
                let (size, color) = (style.size, style.color);
                write!(
                    out,
                    "BT /{font} {size:.2} Tf {color} rg 1 0 0 1 {x:.2} {y:.2} Tm <"
                )
                .unwrap();
                for byte in bytes {
                    write!(out, "{byte:02X}").unwrap();
                }
                out.push_str("> Tj ET\n");
            }
            Paint::Rect {
                origin: Point { x, y },
                width,
                height,
                color,
            } => {
                writeln!(
                    out,
                    "q {color} rg {x:.2} {y:.2} {width:.2} {height:.2} re f Q"
                )
                .unwrap();
            }
            Paint::Image { index, matrix } => {
                let [w, _, _, h, x, y] = matrix.0;
                writeln!(out, "q {w:.2} 0 0 {h:.2} {x:.2} {y:.2} cm /Im{index} Do Q").unwrap();
            }
        }
    }
    out
}
