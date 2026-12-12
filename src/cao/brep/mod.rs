//! Native BREP container interface.

mod parser;
mod value;
mod writer;

pub use parser::read;
pub use value::BrepDocument;
pub use writer::write;
