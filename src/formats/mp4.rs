use std::path::Path;

use ffmpeg_next::{
    Dictionary, Packet, Rational,
    codec::{Context, Id},
    encoder,
    format::{self, Pixel},
    frame::Video,
};

pub fn generate(path: &Path, target_bytes: u64) {
    const FPS: i32 = 30;
    const WIDTH: u32 = 640;
    const HEIGHT: u32 = 360;
    const DURATION_SECS: i64 = 10;

    let bit_rate = (target_bytes * 8) / DURATION_SECS as u64;

    let codec = encoder::find(Id::H264).unwrap();
    let mut output = format::output(path).unwrap();
    let mut stream = output.add_stream(codec).unwrap();

    let context = Context::new_with_codec(codec);
    let mut encoder = context.encoder().video().unwrap();

    encoder.set_width(WIDTH);
    encoder.set_height(HEIGHT);
    encoder.set_format(Pixel::YUV420P);
    encoder.set_frame_rate(Some(Rational(FPS, 1)));
    encoder.set_time_base(Rational(1, FPS));
    encoder.set_bit_rate(bit_rate as usize);

    let bit_rate_str = bit_rate.to_string();
    let mut options = Dictionary::new();
    options.set("preset", "ultrafast");
    options.set("tune", "zerolatency");
    options.set("level", "62");
    options.set("nal-hrd", "cbr");
    options.set("b", &bit_rate_str);
    options.set("minrate", &bit_rate_str);
    options.set("maxrate", &bit_rate_str);
    options.set("bufsize", &bit_rate_str);

    let mut encoder = encoder.open_as_with(codec, options).unwrap();
    stream.set_parameters(&encoder);

    let stream_index = stream.index();
    output.write_header().unwrap();

    let total_frames = DURATION_SECS * FPS as i64;
    let mut packet = Packet::empty();

    for pts in 0..total_frames {
        let mut frame = Video::new(Pixel::YUV420P, WIDTH, HEIGHT);
        frame.set_pts(Some(pts));
        for sample in frame.data_mut(1) {
            *sample = 128;
        }
        for sample in frame.data_mut(2) {
            *sample = 128;
        }

        encoder.send_frame(&frame).unwrap();
        while encoder.receive_packet(&mut packet).is_ok() {
            packet.set_stream(stream_index);
            packet.write_interleaved(&mut output).unwrap();
        }
    }

    encoder.send_eof().unwrap();
    while encoder.receive_packet(&mut packet).is_ok() {
        packet.set_stream(stream_index);
        packet.write_interleaved(&mut output).unwrap();
    }

    output.write_trailer().unwrap();
}
