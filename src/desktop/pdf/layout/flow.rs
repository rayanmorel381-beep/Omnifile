use super::font::symbol_code;
pub(super) use super::font::{Face, width};
use super::geometry::Point;
use super::page::Paint;
use crate::desktop::pdf::encoding::encode_win_ansi;

pub(super) const LEFT: f32 = 48.0;
pub(super) const RIGHT: f32 = 564.0;
const TOP: f32 = 744.0;
const BOTTOM: f32 = 48.0;

#[derive(Clone, Copy, PartialEq)]
pub(in crate::desktop::pdf) struct Style {
    pub face: Face,
    pub size: f32,
    pub color: &'static str,
}

pub(super) const NORMAL: Style = Style {
    face: Face::Regular,
    size: 10.5,
    color: "0.1 0.14 0.2",
};
pub(super) const MUTED: Style = Style {
    size: 9.0,
    color: "0.33 0.39 0.46",
    ..NORMAL
};

pub(super) struct Flow {
    pub pages: Vec<Vec<Paint>>,
    pub y: f32,
}

impl Flow {
    pub fn new() -> Self {
        Self {
            pages: vec![Vec::new()],
            y: TOP,
        }
    }

    pub fn reserve(&mut self, height: f32) {
        // Keep oversized content on the first page rather than emitting a blank page.
        if self.y - height < BOTTOM && self.y < TOP {
            self.pages.push(Vec::new());
            self.y = TOP;
        }
    }

    pub fn gap(&mut self, height: f32) {
        self.y -= height;
    }

    pub fn paint(&mut self) -> &mut Vec<Paint> {
        self.pages.last_mut().expect("at least one page")
    }

    pub fn rect(&mut self, x: f32, top: f32, width: f32, height: f32, color: &'static str) {
        self.paint().push(Paint::Rect {
            origin: Point::new(x.into(), (top - height).into()),
            width,
            height,
            color,
        });
    }

    pub fn put(&mut self, x: f32, y: f32, text: &str, style: Style) -> Result<f32, char> {
        let mut current = style.face;
        let mut run = Vec::new();
        let mut advance = 0.0;
        let mut start = x;
        for ch in text.chars() {
            let (face, byte) = match encode_win_ansi(ch) {
                Some(byte) => (style.face, byte),
                None => (Face::Symbol, symbol_code(ch).ok_or(ch)?),
            };
            if face != current && !run.is_empty() {
                self.run(
                    current,
                    style,
                    Point::new(start.into(), y.into()),
                    std::mem::take(&mut run),
                );
                start = x + advance;
            }
            current = face;
            advance += width(ch, current, style.size);
            run.push(byte);
        }
        if !run.is_empty() {
            self.run(current, style, Point::new(start.into(), y.into()), run);
        }
        Ok(advance)
    }

    fn run(&mut self, face: Face, style: Style, origin: Point, bytes: Vec<u8>) {
        self.paint().push(Paint::Text {
            origin,
            style: Style { face, ..style },
            bytes,
        });
    }
}

pub(super) fn measure(text: &str, style: Style) -> f32 {
    text.chars()
        .map(|ch| width(ch, style.face, style.size))
        .sum()
}

pub(super) fn pieces(text: &str, max: f32, style: Style) -> Vec<String> {
    super::widths::split_measured(text, max, |ch| width(ch, style.face, style.size))
}
