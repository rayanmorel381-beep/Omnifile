mod bits;
pub(crate) mod decode;
mod header;
mod parser;
mod residual;
mod subframe;
mod value;
pub(crate) mod writer;

pub use decode::decode_flac;
pub use parser::inspect_flac;
pub use value::{FlacAudio, FlacStreamInfo};
pub use writer::write_flac;
