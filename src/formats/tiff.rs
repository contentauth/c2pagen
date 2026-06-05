use std::path::Path;

use crate::formats::{FormatError, make_gray_image};

pub fn generate(path: &Path, w: u32, h: u32) -> Result<(), FormatError> {
    make_gray_image(w, h)?.save(path)?;
    Ok(())
}
