use std::path::Path;

use ffmpeg_next::codec::Id;

use crate::formats::{AUDIO_SAMPLE_RATE, FormatError, write_audio};

pub fn generate(path: &Path, target_bytes: u64) -> Result<(), FormatError> {
    let total_samples = (target_bytes as f64 / 16_000.0 * AUDIO_SAMPLE_RATE as f64) as i64;
    write_audio(path, Id::MP3, total_samples, 128_000)
}
