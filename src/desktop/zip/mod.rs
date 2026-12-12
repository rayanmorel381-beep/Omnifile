//! Bounded in-memory ZIP packages.

mod entry;
mod error;
mod parser;
mod value;
mod writer;

pub use crate::core::omni::compression::reader::deflate::DeflateInfo;
pub use error::ZipError;
pub use parser::ZipArchive;
pub use value::{Compression, ZipEntry};
pub use writer::{write_deflated_zip, write_stored_zip};
