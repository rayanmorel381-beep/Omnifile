use crate::core::omni::{errors::ConvertError, parser::utf8_error};
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Reads plain UTF-8 one line at a time, keeping LF, CRLF and any initial BOM.
/// The last line is returned even if it does not end with a line break.
///
/// Memory grows with the longest line, not with the file size. Errors stop
/// iteration; an invalid UTF-8 line reports its original byte offset.
pub fn read_txt_lines<R: BufRead>(
    mut source: R,
) -> impl Iterator<Item = Result<String, ConvertError>> {
    let (mut offset, mut line, mut done) = (0usize, 1usize, false);
    std::iter::from_fn(move || {
        if done {
            return None;
        }
        let mut bytes = Vec::new();
        match source.read_until(b'\n', &mut bytes) {
            Ok(0) => {
                done = true;
                None
            }
            Ok(count) => match String::from_utf8(bytes) {
                Ok(text) => {
                    offset += count;
                    line += 1;
                    Some(Ok(text))
                }
                Err(error) => {
                    done = true;
                    let mut error = utf8_error(
                        crate::api::Format::Txt,
                        error.as_bytes(),
                        error.utf8_error(),
                    );
                    if let Some(context) = &mut error.context {
                        context.offset += offset;
                        context.line = line;
                    }
                    Some(Err(error))
                }
            },
            Err(error) => {
                done = true;
                Some(Err(ConvertError::parse(format!(
                    "cannot read TXT line {line}: {error}"
                ))))
            }
        }
    })
}

pub(crate) fn validate_file(path: &Path) -> Result<(), ConvertError> {
    let file = std::fs::File::open(path).map_err(|error| ConvertError::parse(error.to_string()))?;
    for line in read_txt_lines(BufReader::new(file)) {
        line?;
    }
    Ok(())
}
