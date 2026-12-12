use super::{bits::Reader, parser::bad, residual::residual};
use crate::api::ConvertError;

pub(super) fn subframe(
    bits: &mut Reader<'_>,
    count: usize,
    depth: u8,
) -> Result<Vec<i64>, ConvertError> {
    if bits.read(1)? != 0 {
        return Err(bad("reserved subframe bit"));
    }
    let kind = bits.read(6)? as u8;
    let wasted = if bits.read(1)? == 0 {
        0
    } else {
        (bits.unary(u64::from(depth - 1))? + 1) as u8
    };
    let width = depth
        .checked_sub(wasted)
        .filter(|n| *n > 0)
        .ok_or_else(|| bad("invalid wasted bit count"))?;
    let mut values = Vec::with_capacity(count);
    match kind {
        0 => values.resize(count, bits.signed(width)?),
        1 => {
            for _ in 0..count {
                values.push(bits.signed(width)?);
            }
        }
        8..=12 | 32..=63 => predict(bits, kind, count, width, &mut values)?,
        _ => return Err(bad("reserved subframe type")),
    }
    for v in &mut values {
        *v <<= wasted;
    }
    Ok(values)
}

fn predict(
    bits: &mut Reader<'_>,
    kind: u8,
    count: usize,
    width: u8,
    values: &mut Vec<i64>,
) -> Result<(), ConvertError> {
    const FIXED: [&[i64]; 5] = [&[], &[1], &[2, -1], &[3, -3, 1], &[4, -6, 4, -1]];
    let fixed = kind < 32;
    let order = usize::from(if fixed { kind - 8 } else { kind - 31 });
    if order > count {
        return Err(bad("predictor order exceeds block size"));
    }
    for _ in 0..order {
        values.push(bits.signed(width)?);
    }
    let mut coeff = [0i64; 32];
    let shift = if fixed {
        coeff[..order].copy_from_slice(FIXED[order]);
        0
    } else {
        let precision = bits.read(4)? as u8 + 1;
        if precision == 16 {
            return Err(bad("reserved LPC precision"));
        }
        let shift = bits.signed(5)?;
        if shift < 0 {
            return Err(bad("negative LPC shift"));
        }
        for c in &mut coeff[..order] {
            *c = bits.signed(precision)?;
        }
        shift as u32
    };
    residual(bits, count, order, |error| {
        let prediction: i64 = coeff[..order]
            .iter()
            .zip(values.iter().rev())
            .map(|(coefficient, previous)| coefficient * previous)
            .sum();
        let sample = (prediction >> shift) + error;
        if !fits(sample, width) {
            return Err(bad("predicted sample exceeds bit depth"));
        }
        values.push(sample);
        Ok(())
    })
}

pub(super) fn fits(sample: i64, width: u8) -> bool {
    let limit = 1i64 << (width - 1);
    (-limit..limit).contains(&sample)
}
