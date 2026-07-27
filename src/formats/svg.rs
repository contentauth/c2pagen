// Copyright 2026 Adobe. All rights reserved.
// This file is licensed to you under the Apache License,
// Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)
// or the MIT license (http://opensource.org/licenses/MIT),
// at your option.

// Unless required by applicable law or agreed to in writing,
// this software is distributed on an "AS IS" BASIS, WITHOUT
// WARRANTIES OR REPRESENTATIONS OF ANY KIND, either express or
// implied. See the LICENSE-MIT and LICENSE-APACHE files for the
// specific language governing permissions and limitations under
// each license.

use std::{fs::File, io::Write, path::Path};

use rand::{Rng, SeedableRng, rngs::SmallRng};

use crate::formats::FormatError;

pub fn generate(path: &Path, width: u32, height: u32) -> Result<(), FormatError> {
    let mut f = File::create(path)?;
    let mut rng = SmallRng::seed_from_u64(0);

    writeln!(f, r#"<?xml version="1.0" encoding="UTF-8"?>"#)?;
    writeln!(
        f,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
    )?;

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
            )?;
            x += STEP;
        }
        y += STEP;
    }

    writeln!(f, "</svg>")?;
    Ok(())
}
