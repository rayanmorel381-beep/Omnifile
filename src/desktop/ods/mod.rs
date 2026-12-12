//! Native OpenDocument Spreadsheet package and workbook support.

mod cell;
mod encode;
mod formula;
mod input;
mod parser;
mod reader;
mod value;
mod writer;
mod xml;

pub(crate) use parser::read;
pub(crate) use writer::write;

#[cfg(test)]
mod tests;
