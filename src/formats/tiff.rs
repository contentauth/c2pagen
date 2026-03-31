use std::path::Path;

use crate::formats::make_gray_image;

pub fn generate(path: &Path, w: u32, h: u32) {
    make_gray_image(w, h).save(&path).unwrap();
}
