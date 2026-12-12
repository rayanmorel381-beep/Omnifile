#[derive(Clone, Copy, Default)]
pub(crate) struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Rect(pub [f64; 4]);

impl Rect {
    pub const LETTER: Self = Self([0.0, 0.0, 612.0, 792.0]);
}

/// PDF's affine mapping [a b c d e f], with translation in e/f.
#[derive(Clone, Copy)]
pub(crate) struct Matrix(pub [f64; 6]);

impl Default for Matrix {
    fn default() -> Self {
        Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0])
    }
}

impl Matrix {
    pub fn offset(x: f64, y: f64) -> Self {
        Self([1.0, 0.0, 0.0, 1.0, x, y])
    }

    pub fn image(width: f64, height: f64, origin: Point) -> Self {
        Self([width, 0.0, 0.0, height, origin.x, origin.y])
    }

    pub fn then(self, outer: Self) -> Self {
        let [a, b, c, d, x, y] = self.0;
        let [e, f, g, h, u, v] = outer.0;
        Self([
            e * a + g * b,
            f * a + h * b,
            e * c + g * d,
            f * c + h * d,
            e * x + g * y + u,
            f * x + h * y + v,
        ])
    }

    pub fn point(self, point: Point) -> Point {
        let [a, b, c, d, x, y] = self.0;
        Point::new(a * point.x + c * point.y + x, b * point.x + d * point.y + y)
    }

    pub fn image_bounds(self) -> Option<Rect> {
        let corners = [
            self.point(Point::new(0.0, 0.0)),
            self.point(Point::new(1.0, 0.0)),
            self.point(Point::new(0.0, 1.0)),
            self.point(Point::new(1.0, 1.0)),
        ];
        if corners
            .iter()
            .any(|point| !point.x.is_finite() || !point.y.is_finite())
        {
            return None;
        }
        let [left, bottom, right, top] = corners.iter().fold(
            [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ],
            |[l, b, r, t], point| {
                [
                    l.min(point.x),
                    b.min(point.y),
                    r.max(point.x),
                    t.max(point.y),
                ]
            },
        );
        Some(Rect([left, bottom, right, top]))
    }
}
