use super::{fonts::Font, position::Position};

#[derive(Default)]
pub(super) struct PageContext {
    pub(super) font: Font,
    pub(super) in_text: bool,
    pub(super) saved: Vec<Font>,
    pub(super) position: Option<Position>,
}

impl PageContext {
    pub(super) fn new(collect_layout: bool) -> Self {
        Self {
            position: collect_layout.then(Position::default),
            ..Self::default()
        }
    }
}
