//! Native GLTF container interface.

mod parser;
mod value;
mod writer;

pub use parser::read;
pub use value::GltfDocument;
pub use writer::write;
