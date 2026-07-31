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

use std::path::Path;

use ffmpeg_next::codec::Id;

use crate::formats::{AUDIO_SAMPLE_RATE, FormatError, write_audio};

pub fn generate(path: &Path, target_bytes: u64) -> Result<(), FormatError> {
    let total_samples = (target_bytes as f64 / 16_000.0 * AUDIO_SAMPLE_RATE as f64) as i64;
    write_audio(path, Id::MP3, total_samples, 128_000)
}
