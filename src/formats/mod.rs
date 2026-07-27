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

pub mod gif;
pub mod jpeg;
pub mod mp3;
pub mod mp4;
pub mod png;
pub mod svg;
pub mod tiff;
pub mod wav;

use std::path::Path;

use ffmpeg_next::{
    ChannelLayout, Packet, Rational,
    codec::{Context, Id},
    encoder,
    format::{self, Sample, sample::Type},
    frame::Audio,
};
use image::GrayImage;
use miette::Diagnostic;
use rand::{Rng, SeedableRng, rngs::SmallRng};
use thiserror::Error;

pub const AUDIO_SAMPLE_RATE: i32 = 44_100;

pub fn write_audio(
    path: &Path,
    codec_id: Id,
    total_samples: i64,
    bit_rate: usize,
) -> Result<(), FormatError> {
    let codec = encoder::find(codec_id).ok_or(ffmpeg_next::Error::EncoderNotFound)?;
    let mut output = format::output(path)?;

    let mut stream = output.add_stream(codec)?;

    let context = Context::new_with_codec(codec);
    let mut encoder = context.encoder().audio()?;

    encoder.set_rate(AUDIO_SAMPLE_RATE);
    encoder.set_channel_layout(ChannelLayout::STEREO);
    let sample_format = codec
        .audio()
        .ok()
        .and_then(|a| a.formats())
        .and_then(|mut f| f.next())
        .unwrap_or(Sample::I16(Type::Packed));
    encoder.set_format(sample_format);
    if bit_rate > 0 {
        encoder.set_bit_rate(bit_rate);
    }
    encoder.set_time_base(Rational(1, AUDIO_SAMPLE_RATE));

    let mut encoder = encoder.open_as(codec)?;
    stream.set_parameters(&encoder);

    let stream_index = stream.index();

    output.write_header()?;

    let frame_size = match encoder.frame_size() {
        0 => 4_096,
        n => n as usize,
    };

    let mut packet = Packet::empty();
    let mut pts = 0;
    let mut remaining = total_samples;

    while remaining > 0 {
        let num_samples = remaining.min(frame_size as i64) as usize;
        let mut frame = Audio::new(sample_format, num_samples, ChannelLayout::STEREO);
        frame.set_pts(Some(pts));
        frame.set_rate(AUDIO_SAMPLE_RATE as u32);

        encoder.send_frame(&frame)?;
        while encoder.receive_packet(&mut packet).is_ok() {
            packet.set_stream(stream_index);
            packet.write_interleaved(&mut output)?;
        }

        pts += num_samples as i64;
        remaining -= num_samples as i64;
    }

    encoder.send_eof()?;
    while encoder.receive_packet(&mut packet).is_ok() {
        packet.set_stream(stream_index);
        packet.write_interleaved(&mut output)?;
    }

    output.write_trailer()?;
    Ok(())
}

pub fn make_gray_image(width: u32, height: u32) -> Result<GrayImage, FormatError> {
    let mut buffer = vec![0u8; (width * height) as usize];
    SmallRng::seed_from_u64(0).fill_bytes(&mut buffer);
    GrayImage::from_vec(width, height, buffer).ok_or(FormatError::ImageBuffer { width, height })
}

/// Errors that can occur while generating image, video, or audio assets.
#[derive(Debug, Error, Diagnostic)]
pub enum FormatError {
    #[error(transparent)]
    #[diagnostic(code(c2pagen::format::io))]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    #[diagnostic(code(c2pagen::format::image))]
    Image(#[from] image::ImageError),

    #[error(transparent)]
    #[diagnostic(code(c2pagen::format::ffmpeg))]
    Ffmpeg(#[from] ffmpeg_next::Error),

    #[error("failed to construct image buffer ({width}x{height})")]
    #[diagnostic(code(c2pagen::format::image_buffer))]
    ImageBuffer { width: u32, height: u32 },
}
