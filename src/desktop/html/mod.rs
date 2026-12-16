mod entity;
mod lexer;
pub mod value;

pub mod parser;
pub mod renderer;
pub mod writer;

pub use crate::core::omni::errors::HtmlErrorKind;
pub use parser::{parse_html, validate_html};
pub use value::HtmlValue;

pub use crate::core::omni::errors::{HtmlError, HtmlErrorPosition};
pub use parser::{DEFAULT_HTML_LIMITS, HtmlLimits, HtmlParser};
pub use parser::{parse_html_with_limits, parse_html_with_max_depth};

pub use writer::{push_html_escaped, push_html_row, push_js_escaped};
