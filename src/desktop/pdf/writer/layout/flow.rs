use std::fmt::Write;

use crate::core::omni::document::desktop::layout;

use super::super::symbols::code;
use crate::desktop::pdf::encoding::encode_win_ansi;

pub(super) const LEFT: f32 = 48.0;
pub(super) const RIGHT: f32 = 564.0;
const TOP: f32 = 744.0;
const BOTTOM: f32 = 48.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Face {
    Regular,
    Bold,
    Italic,
    Mono,
    Symbol,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Style {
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
    pub pages: Vec<String>,
    pub y: f32,
}

impl Flow {
    pub fn new() -> Self {
        Self {
            pages: vec![String::new()],
            y: TOP,
        }
    }

    pub fn reserve(&mut self, height: f32) {
        if layout::needs_new_page(self.y, height, TOP, BOTTOM) {
            self.pages.push(String::new());
            self.y = TOP;
        }
    }

    pub fn gap(&mut self, height: f32) {
        self.y -= height;
    }

    pub fn raw(&mut self) -> &mut String {
        self.pages.last_mut().expect("at least one page")
    }

    pub fn rect(&mut self, x: f32, top: f32, width: f32, height: f32, color: &str) {
        writeln!(
            self.raw(),
            "q {color} rg {x:.2} {:.2} {width:.2} {height:.2} re f Q",
            top - height
        )
        .unwrap();
    }

    pub fn put(&mut self, x: f32, y: f32, text: &str, style: Style) -> Result<f32, char> {
        let mut current = style.face;
        let mut run = String::new();
        let mut advance = 0.0;
        let mut start = x;
        for ch in text.chars() {
            let (face, byte) = match encode_win_ansi(ch) {
                Some(byte) => (style.face, byte),
                None => (Face::Symbol, code(ch).ok_or(ch)?),
            };
            if face != current && !run.is_empty() {
                self.run(current, style, start, y, &run);
                start = x + advance;
                run.clear();
            }
            current = face;
            advance += width(ch, current, style.size);
            write!(run, "{byte:02X}").unwrap();
        }
        if !run.is_empty() {
            self.run(current, style, start, y, &run);
        }
        Ok(advance)
    }

    fn run(&mut self, face: Face, style: Style, x: f32, y: f32, hex: &str) {
        let font = match face {
            Face::Regular => "F1",
            Face::Bold => "F2",
            Face::Italic => "F3",
            Face::Mono => "F4",
            Face::Symbol => "F5",
        };
        let Style { size, color, .. } = style;
        writeln!(
            self.raw(),
            "BT /{font} {size:.2} Tf {color} rg 1 0 0 1 {x:.2} {y:.2} Tm <{hex}> Tj ET"
        )
        .unwrap();
    }
}

pub(super) fn width(ch: char, face: Face, size: f32) -> f32 {
    if matches!(face, Face::Mono | Face::Symbol) || encode_win_ansi(ch).is_none() {
        return size * 0.6;
    }
    size * super::widths::units(encode_win_ansi(ch).unwrap_or(b'?'), face == Face::Bold)
}

pub(super) fn measure(text: &str, style: Style) -> f32 {
    text.chars()
        .map(|ch| width(ch, style.face, style.size))
        .sum()
}

pub(super) fn pieces(text: &str, max: f32, style: Style) -> Vec<String> {
    layout::split_measured(text, max, |ch| width(ch, style.face, style.size))
}
