//! Native FBX container interface.

mod parser;
mod value;
mod writer;

pub use parser::read;
pub use value::FbxDocument;
pub use writer::write;
