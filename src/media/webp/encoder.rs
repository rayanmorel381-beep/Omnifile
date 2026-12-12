use super::{
    bits::Writer,
    coding::{Code, simple},
    container, distance,
};
use crate::core::omni::{
    errors::{ExchangeError, ExchangeResult},
    raster::Raster,
};

const GREEN_ALPHABET: usize = 280;

pub(crate) fn encode(image: &Raster) -> ExchangeResult<Vec<u8>> {
    let count = container::pixel_count(image.width as usize, image.height as usize)?;
    if image.rgba.len() != count * 4 {
        return Err(ExchangeError::Invalid("invalid WebP RGBA buffer"));
    }
    let mut writer = Writer::default();
    writer.write(0x2f, 8);
    writer.write(image.width as usize - 1, 14);
    writer.write(image.height as usize - 1, 14);
    writer.write(
        usize::from(image.rgba.chunks_exact(4).any(|p| p[3] != 255)),
        1,
    );
    writer.write(0, 6); // Version, no transforms, no color cache, a single prefix group.

    let (mut green, mut red, mut blue, mut alpha) =
        ([0; GREEN_ALPHABET], [0; 256], [0; 256], [0; 256]);
    visit_pixels(&image.rgba, |start, run| {
        if run == 0 {
            let rgba = &image.rgba[start * 4..][..4];
            green[rgba[1] as usize] += 1;
            red[rgba[0] as usize] += 1;
            blue[rgba[2] as usize] += 1;
            alpha[rgba[3] as usize] += 1;
        } else {
            green[256 + distance::shorten(run).0] += 1;
        }
    });
    let green = Code::write(&mut writer, &green);
    let red = Code::write(&mut writer, &red);
    let blue = Code::write(&mut writer, &blue);
    let alpha = Code::write(&mut writer, &alpha);
    simple(&mut writer, &[1]); // VP8L plane-distance code 2: one pixel left.

    visit_pixels(&image.rgba, |start, run| {
        if run == 0 {
            let rgba = &image.rgba[start * 4..][..4];
            green.emit(&mut writer, rgba[1] as usize);
            red.emit(&mut writer, rgba[0] as usize);
            blue.emit(&mut writer, rgba[2] as usize);
            alpha.emit(&mut writer, rgba[3] as usize);
        } else {
            let (code, extra, bits) = distance::shorten(run);
            green.emit(&mut writer, 256 + code);
            writer.write(extra, bits);
        }
    });
    Ok(container::wrap(&writer.finish()))
}

fn visit_pixels(input: &[u8], visit: impl FnMut(usize, usize)) {
    crate::core::omni::compression::compress::lz77::visit_repeated(
        input.len() / 4,
        4096,
        |a, b| input[a * 4..][..4] == input[b * 4..][..4],
        visit,
    );
}
