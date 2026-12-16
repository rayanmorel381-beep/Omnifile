pub(crate) mod codec;
mod parser;
mod value;
mod writer;

pub use parser::parse_wav;
pub use value::Wave;
pub use writer::write_wav;
