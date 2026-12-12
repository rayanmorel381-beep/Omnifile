mod parser;
mod value;
pub(crate) mod wave;
mod writer;

pub use parser::parse_wav;
pub use value::Wave;
pub use writer::write_wav;
