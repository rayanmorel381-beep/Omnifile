use crate::core::omni::errors::{ExchangeError, ExchangeResult};

pub(super) fn restore(
    pixels: &mut [u32],
    width: usize,
    height: usize,
    shift: u8,
    modes: &[u32],
) -> ExchangeResult<()> {
    let stride = width.div_ceil(1 << shift);
    for y in 0..height {
        for x in 0..width {
            let at = y * width + x;
            let pred = match (x, y) {
                (0, 0) => 0xff00_0000,
                (_, 0) => pixels[at - 1],
                (0, _) => pixels[at - width],
                _ => {
                    let l = pixels[at - 1];
                    let t = pixels[at - width];
                    let tl = pixels[at - width - 1];
                    let tr = pixels[at - width + 1];
                    let mode = (modes[(y >> shift) * stride + (x >> shift)] >> 8) as u8;
                    predict(mode, l, t, tl, tr)?
                }
            };
            pixels[at] = add(pixels[at], pred);
        }
    }
    Ok(())
}

pub(super) fn add(first: u32, second: u32) -> u32 {
    let a = first.to_be_bytes();
    let b = second.to_be_bytes();
    u32::from_be_bytes(std::array::from_fn(|i| a[i].wrapping_add(b[i])))
}

fn predict(mode: u8, l: u32, t: u32, tl: u32, tr: u32) -> ExchangeResult<u32> {
    Ok(match mode {
        0 => 0xff00_0000,
        1 => l,
        2 => t,
        3 => tr,
        4 => tl,
        5 => average(average(l, tr), t),
        6 => average(l, tl),
        7 => average(l, t),
        8 => average(tl, t),
        9 => average(t, tr),
        10 => average(average(l, tl), average(t, tr)),
        11 => select(l, t, tl),
        12 => clamp(l, t, tl, false),
        13 => clamp(average(l, t), 0, tl, true),
        _ => return Err(ExchangeError::Invalid("invalid WebP predictor mode")),
    })
}

fn average(first: u32, second: u32) -> u32 {
    (first & second) + (((first ^ second) & 0xfefe_fefe) >> 1)
}

fn select(l: u32, t: u32, tl: u32) -> u32 {
    let a = l.to_be_bytes();
    let b = t.to_be_bytes();
    let c = tl.to_be_bytes();
    let d_l: u16 = (0..4).map(|i| u16::from(b[i].abs_diff(c[i]))).sum();
    let d_t: u16 = (0..4).map(|i| u16::from(a[i].abs_diff(c[i]))).sum();
    if d_l < d_t { l } else { t }
}

fn clamp(first: u32, second: u32, third: u32, half: bool) -> u32 {
    let a = first.to_be_bytes();
    let b = second.to_be_bytes();
    let c = third.to_be_bytes();
    u32::from_be_bytes(std::array::from_fn(|i| {
        let a = i16::from(a[i]);
        let b = i16::from(b[i]);
        let c = i16::from(c[i]);
        let value = if half { a + (a - c) / 2 } else { a + b - c };
        value.clamp(0, 255) as u8
    }))
}
