//! Native GLB container interface.

mod parser;
mod value;
mod writer;

pub use parser::{read, read_geometry};
pub use value::GlbDocument;
pub use writer::write;
