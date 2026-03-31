use std::{fs::File, path::Path};

use image::codecs::png::{CompressionType, FilterType, PngEncoder};

use crate::formats::make_gray_image;

pub fn generate(path: &Path, w: u32, h: u32) {
    make_gray_image(w, h)
        .write_with_encoder(PngEncoder::new_with_quality(
            File::create(path).unwrap(),
            CompressionType::Uncompressed,
            FilterType::NoFilter,
        ))
        .unwrap();
}
