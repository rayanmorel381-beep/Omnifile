use crate::desktop::pdf::{
    layout::geometry::{Matrix, Point},
    parser::syntax::Value,
};

#[derive(Clone, Copy, Default)]
struct Graphics {
    matrix: Matrix,
    leading: f64,
    rise: f64,
}

#[derive(Default)]
pub(super) struct Position {
    graphics: Graphics,
    saved: Vec<Graphics>,
    line: Matrix,
    cursor: Option<Matrix>,
}

impl Position {
    pub fn operator(&mut self, word: &[u8], operands: &[Value], in_text: bool) {
        match word {
            b"q" if self.saved.len() < 128 => self.saved.push(self.graphics),
            b"Q" => self.graphics = self.saved.pop().unwrap_or_default(),
            b"cm" => {
                if let Some(matrix) = numbers::<6>(operands) {
                    self.graphics.matrix = Matrix(matrix).then(self.graphics.matrix);
                }
            }
            b"BT" => {
                self.line = Matrix::default();
                self.cursor = Some(self.line);
            }
            b"Tm" if in_text => {
                if let Some(matrix) = numbers::<6>(operands) {
                    self.line = Matrix(matrix);
                    self.cursor = Some(self.line);
                }
            }
            b"Td" | b"TD" if in_text => {
                if let Some([x, y]) = numbers::<2>(operands) {
                    if word == b"TD" {
                        self.graphics.leading = -y;
                    }
                    self.advance_line(x, y);
                }
            }
            b"TL" if in_text => {
                if let Some([leading]) = numbers::<1>(operands) {
                    self.graphics.leading = leading;
                }
            }
            b"Ts" if in_text => {
                if let Some([rise]) = numbers::<1>(operands) {
                    self.graphics.rise = rise;
                }
            }
            b"T*" | b"'" | b"\"" if in_text => self.advance_line(0.0, -self.graphics.leading),
            _ => {}
        }
    }

    pub fn origin(&self) -> Option<Point> {
        let point = self
            .cursor?
            .then(self.graphics.matrix)
            .point(Point::new(0.0, self.graphics.rise));
        (point.x.is_finite() && point.y.is_finite()).then_some(point)
    }

    pub fn matrix(&self) -> Option<Matrix> {
        self.graphics
            .matrix
            .0
            .iter()
            .all(|v| v.is_finite())
            .then_some(self.graphics.matrix)
    }

    pub fn unknown_advance(&mut self) {
        self.cursor = None;
    }

    fn advance_line(&mut self, x: f64, y: f64) {
        self.line = Matrix::offset(x, y).then(self.line);
        self.cursor = Some(self.line);
    }
}

fn numbers<const N: usize>(operands: &[Value]) -> Option<[f64; N]> {
    let source = operands.get(operands.len().checked_sub(N)?..)?;
    let mut result = [0.0; N];
    for (out, value) in result.iter_mut().zip(source) {
        *out = value.real()?;
    }
    Some(result)
}
