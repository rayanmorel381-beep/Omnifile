pub(crate) mod parser;
mod rate;
mod value;
mod writer;

pub use parser::parse_aiff;
pub use value::Aiff;
pub use writer::write_aiff;
pub(crate) use writer::write_omni;
