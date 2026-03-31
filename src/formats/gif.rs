use std::path::Path;

use image::DynamicImage;

use crate::formats::make_gray_image;

pub fn generate(path: &Path, w: u32, h: u32) {
    DynamicImage::ImageLuma8(make_gray_image(w, h))
        .into_rgb8()
        .save(&path)
        .unwrap();
}
