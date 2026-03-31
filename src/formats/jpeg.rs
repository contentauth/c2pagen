use std::{fs::File, path::Path};

use image::codecs::jpeg::JpegEncoder;

use crate::formats::make_gray_image;

pub fn generate(path: &Path, w: u32, h: u32) {
    make_gray_image(w, h)
        .write_with_encoder(JpegEncoder::new_with_quality(
            File::create(path).unwrap(),
            100,
        ))
        .unwrap();
}
