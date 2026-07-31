# `c2pagen`

[![check](https://github.com/ok-nick/c2pagen/actions/workflows/check.yml/badge.svg)](https://github.com/ok-nick/c2pagen/actions/workflows/check.yml)

`c2pagen` is a CLI for bulk generating reproducible C2PA assets for testing and benchmarking C2PA tooling. Assets are generated from configurable presets spanning a range of formats, sizes, and manifest complexities.

## Supported Formats

- **Image:** JPEG, PNG, GIF, TIFF, SVG
- **Audio:** WAV, MP3
- **Video:** MP4

Please [create an issue](https://github.com/ok-nick/c2pagen/issues) if you'd like to see another format or preset supported.

## Installation
Install the prerequisites using your system package manager:
- [`pkg-config`](https://pkgconfig.freedesktop.org/)
- [`ffmpeg`](https://www.ffmpeg.org/) (development libraries)

### Installing from `cargo`
Install from the latest release:
```bash
$ cargo install c2pagen --locked
```

### Installing from source
Install from the latest `main` branch:
```bash
$ cargo install --git https://github.com/contentauth/c2pagen --locked
```

