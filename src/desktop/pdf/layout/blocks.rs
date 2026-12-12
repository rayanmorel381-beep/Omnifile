use super::assets::PdfImageAsset;
use super::assets::fit_image;
use super::page::Paint;
use super::{
    assets::dimensions,
    flow::{Face, Flow, MUTED, NORMAL, RIGHT, Style, pieces},
    inline::paragraph,
    table,
};
use crate::desktop::pdf::layout::geometry::{Matrix, Point};
use crate::desktop::txt::parser::{Block, Span};

pub(super) struct Composer<'a, 'b> {
    pub flow: Flow,
    assets: &'a [PdfImageAsset<'b>],
    pub used: Vec<&'a PdfImageAsset<'b>>,
}

impl<'a, 'b> Composer<'a, 'b> {
    pub fn new(assets: &'a [PdfImageAsset<'b>]) -> Self {
        Self {
            flow: Flow::new(),
            assets,
            used: Vec::new(),
        }
    }

    pub fn block(&mut self, node: &Block, x: f32) -> Result<(), char> {
        match node {
            Block::Document { children } => {
                for child in children {
                    self.block(child, x)?;
                }
            }
            Block::Heading { level, text } => {
                let size = match level {
                    1 => 26.0,
                    2 => 19.0,
                    3 => 15.0,
                    _ => 12.5,
                };
                let style = Style {
                    face: Face::Bold,
                    size,
                    color: "0.11 0.22 0.38",
                };
                self.flow.reserve(size + 30.0);
                self.flow.gap(5.0);
                paragraph(self, &[Span::Text(text.clone())], x, style)?;
                self.flow.gap(6.0);
            }
            Block::Paragraph { spans } if self.image_row(spans, x) => {}
            Block::Paragraph { spans } | Block::ListItem { children: spans } => {
                paragraph(self, spans, x, NORMAL)?;
                self.flow.gap(6.0);
            }
            Block::List { ordered, items } => {
                for (i, item) in items.iter().enumerate() {
                    self.flow.reserve(15.0);
                    let marker = if *ordered {
                        format!("{}.", i + 1)
                    } else {
                        "•".to_owned()
                    };
                    self.flow.put(x, self.flow.y - 10.5, &marker, NORMAL)?;
                    self.block(item, (x + 18.0).min(RIGHT - 90.0))?;
                }
            }
            Block::CodeBlock { content, .. } => self.code(content, x)?,
            Block::ThematicBreak => {
                self.flow.reserve(15.0);
                self.flow
                    .rect(x, self.flow.y - 5.0, RIGHT - x, 0.65, "0.77 0.81 0.87");
                self.flow.gap(15.0);
            }
            Block::BlockQuote { children } => {
                self.flow.reserve(17.0);
                self.flow.rect(x, self.flow.y, 2.0, 13.0, "0.35 0.54 0.76");
                for child in children {
                    self.block(child, (x + 10.0).min(RIGHT - 90.0))?;
                }
            }
            Block::Table { headers, rows } => table::draw(&mut self.flow, headers, rows, x)?,
        }
        Ok(())
    }

    fn code(&mut self, code: &str, x: f32) -> Result<(), char> {
        let style = Style {
            face: Face::Mono,
            size: 9.25,
            ..NORMAL
        };
        for line in code.lines() {
            let line = line.replace('\t', "    ");
            for row in pieces(&line, RIGHT - x - 12.0, style) {
                self.flow.reserve(14.0);
                let top = self.flow.y;
                self.flow.rect(x, top, RIGHT - x, 14.0, "0.94 0.96 0.98");
                self.flow.put(x + 6.0, top - 10.7, &row, style)?;
                self.flow.gap(14.0);
            }
        }
        self.flow.gap(8.0);
        Ok(())
    }

    fn image_row(&mut self, spans: &[Span], x: f32) -> bool {
        let mut row = Vec::new();
        let mut total = 0.0;
        for span in spans {
            match span {
                Span::Text(text) if text.trim().is_empty() => {}
                Span::Image { url, .. } => {
                    let Some((image, (w, h))) = self.find_image(url) else {
                        return false;
                    };
                    let (w, h) = (f32::from(w) * 0.75, f32::from(h) * 0.75);
                    if h > 32.0 {
                        return false;
                    }
                    total += w + 5.0;
                    row.push((image, w, h));
                }
                _ => return false,
            }
        }
        if row.is_empty() || total - 5.0 > RIGHT - x {
            return false;
        }
        let h = row.iter().map(|(_, _, h)| *h).fold(0.0_f32, f32::max);
        self.flow.reserve(h + 7.0);
        let y = self.flow.y - h;
        let mut left = x;
        for (image, w, h) in row {
            self.draw_image(image, left, y, w, h);
            left += w + 5.0;
        }
        self.flow.gap(h + 7.0);
        true
    }

    fn find_image(&self, url: &str) -> Option<(&'a PdfImageAsset<'b>, (u16, u16))> {
        self.assets
            .iter()
            .filter(|a| a.source == url)
            .find_map(|asset| dimensions(asset.jpeg).map(|size| (asset, size)))
    }

    fn draw_image(&mut self, asset: &'a PdfImageAsset<'b>, x: f32, y: f32, w: f32, h: f32) {
        let i = if let Some(i) = self.used.iter().position(|a| std::ptr::eq(*a, asset)) {
            i
        } else {
            self.used.push(asset);
            self.used.len() - 1
        };
        let matrix = Matrix::image(w.into(), h.into(), Point::new(x.into(), y.into()));
        self.flow.paint().push(Paint::Image { index: i, matrix });
    }

    pub fn image(&mut self, x: f32, alt: &str, url: &str) -> Result<(), char> {
        if let Some((asset, (w, h))) = self.find_image(url) {
            let (w, h) = (f32::from(w), f32::from(h));
            let (w, h) = fit_image(w, h, RIGHT - x, 510.0, 0.75);
            self.flow.reserve(h + 7.0);
            let y = self.flow.y - h;
            self.draw_image(asset, x, y, w, h);
            self.flow.gap(h + 7.0);
        } else {
            let label = if alt.is_empty() {
                "[Image unavailable]".to_owned()
            } else {
                format!("[Image unavailable: {alt}]")
            };
            paragraph(self, &[Span::Text(label)], x, MUTED)?;
        }
        Ok(())
    }
}
