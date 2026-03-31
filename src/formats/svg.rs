use std::{fs::File, io::Write, path::Path};

use rand_chacha::{
    ChaCha8Rng,
    rand_core::{Rng, SeedableRng},
};

pub fn generate(path: &Path, width: u32, height: u32) {
    let mut f = File::create(path).unwrap();
    let mut rng = ChaCha8Rng::seed_from_u64(0);

    writeln!(f, r#"<?xml version="1.0" encoding="UTF-8"?>"#).unwrap();
    writeln!(
        f,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
    )
    .unwrap();

    const STEP: u32 = 32;
    let mut y = 0;
    while y < height {
        let tile_height = STEP.min(height - y);
        let mut x = 0;
        while x < width {
            let tile_width = STEP.min(width - x);
            let rgb = rng.next_u32();
            let r = (rgb >> 16) as u8;
            let g = (rgb >> 8) as u8;
            let b = rgb as u8;
            writeln!(
                f,
                r##"  <rect x="{x}" y="{y}" width="{tile_width}" height="{tile_height}" fill="#{r:02x}{g:02x}{b:02x}"/>"##
            )
            .unwrap();
            x += STEP;
        }
        y += STEP;
    }

    writeln!(f, "</svg>").unwrap();
}
