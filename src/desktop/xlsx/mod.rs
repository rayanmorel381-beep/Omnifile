//! Native workbook support for SpreadsheetML packages.

mod cell;
mod input;
mod package;
mod parser;
mod reader;
mod sheet_writer;
mod text;
mod value;
mod writer;

pub(crate) use parser::read;
pub(crate) use writer::write;

#[cfg(test)]
mod tests;
