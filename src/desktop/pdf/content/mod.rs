use super::{
    layout::{font::Face, geometry::Point, page::Paint},
    value::{PdfColor, PdfFontRef, PdfImageRef, PdfPageContent, PdfTextRun},
};

#[derive(Clone, Debug, Default)]
pub(crate) struct ContentBuilder {
    page: PdfPageContent,
}

impl ContentBuilder {
    pub(crate) fn new(width: f32, height: f32) -> Self {
        Self {
            page: PdfPageContent {
                contents: Vec::new(),
                width,
                height,
            },
        }
    }
    pub(crate) fn text(mut self, run: PdfTextRun) -> Self {
        self.page.contents.push(super::value::PdfContent::Text(run));
        self
    }
    pub(crate) fn rectangle(
        mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: PdfColor,
    ) -> Self {
        self.page
            .contents
            .push(super::value::PdfContent::Rectangle {
                x: x.into(),
                y: y.into(),
                width,
                height,
                color,
            });
        self
    }
    pub(crate) fn image(mut self, image: PdfImageRef) -> Self {
        self.page
            .contents
            .push(super::value::PdfContent::Image(image));
        self
    }
    pub(crate) fn finish(self) -> PdfPageContent {
        self.page
    }
}

pub(in crate::desktop::pdf) fn from_paint(commands: Vec<Paint>) -> Vec<super::value::PdfContent> {
    let mut builder = ContentBuilder::new(612.0, 792.0);
    for command in commands {
        builder = match command {
            Paint::Text {
                origin: Point { x, y },
                style,
                bytes,
            } => builder.text(PdfTextRun {
                text: String::from_utf8_lossy(&bytes).into_owned(),
                encoded: bytes,
                font: PdfFontRef {
                    resource: match style.face {
                        Face::Regular => "F1",
                        Face::Bold => "F2",
                        Face::Italic => "F3",
                        Face::Mono => "F4",
                        Face::Symbol => "F5",
                    }
                    .into(),
                    family: match style.face {
                        Face::Mono => "Courier",
                        Face::Symbol => "OmniSymbols",
                        _ => "Helvetica",
                    }
                    .into(),
                    bold: matches!(style.face, Face::Bold),
                    italic: matches!(style.face, Face::Italic),
                },
                size: style.size,
                x,
                y,
                color: parse_color(style.color),
            }),
            Paint::Rect {
                origin: Point { x, y },
                width,
                height,
                color,
            } => builder.rectangle(x as f32, y as f32, width, height, parse_color(color)),
            Paint::Image { index, matrix } => builder.image(PdfImageRef {
                resource: format!("Im{index}"),
                matrix: matrix.0,
            }),
        };
    }
    builder.finish().contents
}

fn parse_color(value: &str) -> PdfColor {
    let mut values = value
        .split_whitespace()
        .filter_map(|item| item.parse().ok());
    PdfColor {
        red: values.next().unwrap_or(0.0),
        green: values.next().unwrap_or(0.0),
        blue: values.next().unwrap_or(0.0),
    }
}
