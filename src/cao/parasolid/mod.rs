//! Native PARASOLID container interface.

mod parser;
mod value;
mod writer;

pub use parser::read;
pub use value::ParasolidDocument;
pub use writer::write;
