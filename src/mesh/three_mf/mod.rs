//! Native THREE_MF container interface.

mod parser;
mod value;
mod writer;

pub use parser::read;
pub use value::ThreeMfDocument;
pub use writer::write;

#[cfg(test)]
mod tests;
