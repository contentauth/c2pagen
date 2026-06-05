use std::{fs::File, path::Path};

use image::codecs::jpeg::JpegEncoder;

use crate::formats::{FormatError, make_gray_image};

pub fn generate(path: &Path, w: u32, h: u32) -> Result<(), FormatError> {
    make_gray_image(w, h)?
        .write_with_encoder(JpegEncoder::new_with_quality(File::create(path)?, 100))?;
    Ok(())
}
