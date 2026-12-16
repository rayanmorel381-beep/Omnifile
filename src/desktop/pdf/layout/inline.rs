use super::widths::words;
use super::{
    blocks::Composer,
    flow::{Face, Flow, RIGHT, Style, measure, pieces, width},
};
use crate::desktop::txt::parser::Span;

pub(super) fn paragraph(
    composer: &mut Composer<'_, '_>,
    spans: &[Span],
    left: f32,
    base: Style,
) -> Result<(), char> {
    let mut line = Line {
        runs: Vec::new(),
        left,
        size: base.size,
        used: 0.0,
    };
    let mut space = false;
    for span in spans {
        let (text, style) = match span {
            Span::Text(t) => (t.as_str(), base),
            Span::Bold(t) => (
                t.as_str(),
                Style {
                    face: Face::Bold,
                    ..base
                },
            ),
            Span::Italic(t) => (
                t.as_str(),
                Style {
                    face: Face::Italic,
                    ..base
                },
            ),
            Span::Code(t) => (
                t.as_str(),
                Style {
                    face: Face::Mono,
                    color: "0.31 0.20 0.39",
                    ..base
                },
            ),
            Span::Link { text, url } => (
                if text.is_empty() {
                    url.as_str()
                } else {
                    text.as_str()
                },
                Style {
                    color: "0.10 0.30 0.61",
                    ..base
                },
            ),
            Span::Image { alt, url } => {
                line.flush(&mut composer.flow)?;
                space = false;
                composer.image(left, alt, url)?;
                continue;
            }
        };
        let mut previous = 0;
        for (start, word) in words(text) {
            space |= start > previous;
            previous = start + word.len();
            for part in pieces(word, RIGHT - left, style) {
                let w = measure(&part, style);
                let gap = if space && line.used > 0.0 {
                    width(' ', style.face, style.size)
                } else {
                    0.0
                };
                if line.used + w + gap > RIGHT - left && line.used > 0.0 {
                    line.flush(&mut composer.flow)?;
                } else if gap > 0.0 {
                    line.add(" ", style, gap);
                }
                line.add(&part, style, w);
                space = false;
            }
        }
        space |= previous < text.len();
    }
    line.flush(&mut composer.flow)
}

struct Line {
    left: f32,
    size: f32,
    used: f32,
    runs: Vec<(String, Style)>,
}

impl Line {
    fn add(&mut self, text: &str, style: Style, advance: f32) {
        if let Some((run, last)) = self.runs.last_mut()
            && *last == style
        {
            run.push_str(text);
        } else {
            self.runs.push((text.to_owned(), style));
        }
        self.used += advance;
    }

    fn flush(&mut self, flow: &mut Flow) -> Result<(), char> {
        if self.runs.is_empty() {
            return Ok(());
        }
        let leading = 1.35 * self.size;
        flow.reserve(leading);
        let y = flow.y - self.size;
        let mut x = self.left;
        for (run, style) in self.runs.drain(..) {
            x += flow.put(x, y, &run, style)?;
        }
        flow.gap(leading);
        self.used = 0.0;
        Ok(())
    }
}
