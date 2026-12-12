//! OpenDocument Text package reading and writing.

mod inline;
mod parser;
mod reader;
mod styles;
mod table;
mod value;
mod write_table;
mod write_text;
mod writer;
mod xml;

pub(crate) use reader::read;
pub(crate) use writer::write;
