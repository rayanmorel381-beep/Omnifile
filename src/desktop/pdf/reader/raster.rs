use crate::core::omni::ocr::process;
use std::{process::Command, time::Instant};

const PAGE_SIZE: &str = "3000";
const MAX_IMAGE: u64 = 10 * 1024 * 1024;

pub(crate) fn raster_page(pdf: &[u8], page: usize, deadline: Instant) -> Result<Vec<u8>, String> {
    let page = page.to_string();
    let image = process::run(
        "pdftoppm",
        Command::new("pdftoppm").args([
            "-f",
            &page,
            "-l",
            &page,
            "-singlefile",
            "-gray",
            "-scale-to",
            PAGE_SIZE,
            "-",
        ]),
        pdf,
        MAX_IMAGE,
        deadline,
    )?;
    if !image.starts_with(b"P5\n") {
        return Err("pdftoppm did not return a grayscale page".to_owned());
    }
    Ok(image)
}
