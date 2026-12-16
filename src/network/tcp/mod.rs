mod error;
mod parser;
mod value;
mod writer;

pub use error::TcpError;
pub use parser::parse;
pub use value::TcpSegment;
pub use writer::write;
