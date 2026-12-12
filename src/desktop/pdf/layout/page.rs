use super::flow::Style;
use super::geometry::{Matrix, Point, Rect};

pub(crate) struct Page {
    pub(crate) bounds: Option<Rect>,
    pub(crate) text: Vec<Run>,
    pub(crate) images: Vec<Image>,
}

impl Page {
    pub(in crate::desktop::pdf) fn new(bounds: Option<Rect>) -> Self {
        Self {
            bounds,
            text: Vec::new(),
            images: Vec::new(),
        }
    }
}

pub(crate) struct Run {
    pub(crate) text: String,
    pub(crate) origin: Option<Point>,
}

pub(crate) struct Image {
    pub(crate) name: String,
    pub(crate) matrix: Matrix,
}

pub(in crate::desktop::pdf) enum Paint {
    Text {
        origin: Point,
        style: Style,
        bytes: Vec<u8>,
    },
    Rect {
        origin: Point,
        width: f32,
        height: f32,
        color: &'static str,
    },
    Image {
        index: usize,
        matrix: Matrix,
    },
}
