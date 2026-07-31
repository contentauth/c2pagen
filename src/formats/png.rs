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

use std::{fs::File, path::Path};

use image::codecs::png::{CompressionType, FilterType, PngEncoder};

use crate::formats::{FormatError, make_gray_image};

pub fn generate(path: &Path, w: u32, h: u32) -> Result<(), FormatError> {
    make_gray_image(w, h)?.write_with_encoder(PngEncoder::new_with_quality(
        File::create(path)?,
        CompressionType::Uncompressed,
        FilterType::NoFilter,
    ))?;
    Ok(())
}
