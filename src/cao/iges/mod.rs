//! Native IGES container interface.

mod parser;
mod value;
mod writer;

pub use parser::read;
pub use value::IgesDocument;
pub use writer::write;
