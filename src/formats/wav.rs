use std::path::Path;

use ffmpeg_next::codec::Id;

use crate::formats::{FormatError, write_audio};

pub fn generate(path: &Path, target_bytes: u64) -> Result<(), FormatError> {
    let total_samples = (target_bytes / 4) as i64;
    write_audio(path, Id::PCM_S16LE, total_samples, 0)
}
