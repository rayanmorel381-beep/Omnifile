use super::{bits::Reader, parser::bad};
use crate::api::ConvertError;
use crate::core::omni::compression::decompress::rice::read_signed;

pub(super) fn residual(
    bits: &mut Reader<'_>,
    count: usize,
    order: usize,
    mut emit: impl FnMut(i64) -> Result<(), ConvertError>,
) -> Result<(), ConvertError> {
    let parameter_bits = match bits.read(2)? {
        0 => 4,
        1 => 5,
        _ => return Err(bad("reserved residual coding method")),
    };
    let partitions = 1usize << bits.read(4)?;
    let per = count / partitions;
    if !count.is_multiple_of(partitions) || per < order || per == 0 {
        return Err(bad("invalid residual partition size"));
    }
    for p in 0..partitions {
        let n = per - if p == 0 { order } else { 0 };
        let parameter = bits.read(parameter_bits)? as u8;
        if parameter == (1 << parameter_bits) - 1 {
            let width = bits.read(5)? as u8;
            for _ in 0..n {
                emit(bits.signed(width)?)?;
            }
        } else {
            for _ in 0..n {
                emit(read_signed(bits, parameter, Reader::unary, Reader::read)?)?;
            }
        }
    }
    Ok(())
}
