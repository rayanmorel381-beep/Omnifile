//! Native reading and writing of DOCX main-story text, headings and tables.

mod parser;
mod reader;
mod value;
mod writer;
mod xml;

pub(crate) use parser::read;
pub(crate) use writer::write;

#[cfg(test)]
mod tests;
