mod entry;
mod parser;
mod value;
mod writer;

pub use crate::core::omni::compression::reader::deflate::DeflateInfo;
pub use crate::core::omni::errors::ZipError;
pub use parser::ZipArchive;
pub use value::{Compression, ZipEntry};
pub use writer::{write_deflated_zip, write_stored_zip};
