pub(crate) mod lexer;
pub mod value;

pub mod parser;
pub mod writer;

pub use crate::core::omni::errors::XmlErrorKind;
pub use parser::{parse_xml, validate_xml};
pub use value::XmlValue;
