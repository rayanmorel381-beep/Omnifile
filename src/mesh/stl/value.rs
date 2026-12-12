use crate::api::ConvertError;

pub(super) const MAX_TRIANGLES: usize = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StlTriangle {
    pub normal: [f64; 3],
    pub vertices: [[f64; 3]; 3],
    /// Raw binary attribute word. ASCII STL cannot represent it.
    pub attribute: u16,
}

impl StlTriangle {
    pub(super) fn values(&self) -> impl Iterator<Item = f64> + '_ {
        self.normal
            .iter()
            .chain(self.vertices.iter().flatten())
            .copied()
    }
}

pub(super) fn invalid(context: &str) -> ConvertError {
    ConvertError::structure(format!("STL: {context}"))
}
