pub mod error;
pub mod parser;
pub mod value;
pub mod writer;
pub use error::Ipv6Error;
pub use parser::parse;
pub use value::Ipv6Packet;
pub use writer::write;
