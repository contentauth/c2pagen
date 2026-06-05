use std::{fmt, fs::File, io, path::Path};

use c2pa::{Builder, CallbackSigner, SigningAlg};
use tempfile::NamedTempFile;

pub mod assets;
pub mod manifests;

pub use assets::PRESETS;

pub const CERTS: &[u8] = include_bytes!("../../tests/fixtures/ed25519.pub");
pub const PRIVATE_KEY: &[u8] = include_bytes!("../../tests/fixtures/ed25519.pem");
pub const MANIFEST_JSON: &str = include_str!("../../tests/fixtures/simple_manifest.json");

pub fn create_signer() -> CallbackSigner {
    let ed_signer = |_: *const (), data: &[u8]| CallbackSigner::ed25519_sign(data, PRIVATE_KEY);
    CallbackSigner::new(ed_signer, SigningAlg::Ed25519, CERTS)
}

// TODO: can we make builders deterministic? use a designated seed for ingredient instance IDs and manifest labels? are there timestamps?
pub fn sign_to_file(src: &Path, dst: &Path, mime: &str, mut builder: Builder) {
    let signer = create_signer();
    let mut src_file = File::open(src).unwrap();
    let mut tmp = NamedTempFile::new().unwrap();
    builder
        .sign(&signer, mime, &mut src_file, &mut tmp)
        .unwrap();
    tmp.persist(dst).unwrap();
}

pub fn sign_manifest_to_file(dst: &Path, mut builder: Builder) {
    let signer = create_signer();
    let mut tmp = NamedTempFile::new().unwrap();
    builder
        .sign(&signer, "application/c2pa", &mut io::empty(), &mut tmp)
        .unwrap();
    tmp.persist(dst).unwrap();
}

/// Supported formats for generation and their configurable properties.
pub enum FormatSpec {
    /// JPEG format.
    Jpeg { width: u32, height: u32 },
    /// PNG format.
    Png { width: u32, height: u32 },
    /// GIF format.
    Gif { width: u32, height: u32 },
    /// TIFF format.
    Tiff { width: u32, height: u32 },
    /// SVG format.
    Svg { width: u32, height: u32 },
    /// WAV format.
    Wav { target_bytes: u64 },
    /// MP3 format.
    Mp3 { target_bytes: u64 },
    /// MP4 format.
    Mp4 { target_bytes: u64 },
}

impl FormatSpec {
    /// Returns the format file extension.
    pub fn ext(&self) -> &'static str {
        match self {
            FormatSpec::Jpeg { .. } => "jpg",
            FormatSpec::Png { .. } => "png",
            FormatSpec::Gif { .. } => "gif",
            FormatSpec::Tiff { .. } => "tiff",
            FormatSpec::Svg { .. } => "svg",
            FormatSpec::Wav { .. } => "wav",
            FormatSpec::Mp3 { .. } => "mp3",
            FormatSpec::Mp4 { .. } => "mp4",
        }
    }
}

impl fmt::Display for FormatSpec {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormatSpec::Jpeg { width, height } => {
                write!(f, "format=jpeg  width={width}  height={height}")
            }
            FormatSpec::Png { width, height } => {
                write!(f, "format=png   width={width}  height={height}")
            }
            FormatSpec::Gif { width, height } => {
                write!(f, "format=gif   width={width}  height={height}")
            }
            FormatSpec::Tiff { width, height } => {
                write!(f, "format=tiff  width={width}  height={height}")
            }
            FormatSpec::Svg { width, height } => {
                write!(f, "format=svg   width={width}  height={height}")
            }
            FormatSpec::Wav { target_bytes } => {
                write!(f, "format=wav   target_bytes={target_bytes}")
            }
            FormatSpec::Mp3 { target_bytes } => {
                write!(f, "format=mp3   target_bytes={target_bytes}")
            }
            FormatSpec::Mp4 { target_bytes } => {
                write!(f, "format=mp4   target_bytes={target_bytes}")
            }
        }
    }
}

/// A preset describes one generated output.
pub enum Preset {
    /// Generates an asset file and optionally signs a C2PA manifest into it.
    Asset {
        name: &'static str,
        tags: &'static [&'static str],
        spec: FormatSpec,
        /// Called to produce `<name>-signed.<ext>`. Receives `(spec, src, dst)`.
        sign: Option<fn(&FormatSpec, &Path, &Path)>,
        /// When `true`, the unsigned asset is also written to the output directory.
        keep_unsigned: bool,
    },
    /// Generates a standalone `.c2pa` manifest store with no underlying asset.
    Manifest {
        name: &'static str,
        tags: &'static [&'static str],
        sign: fn(&Path),
    },
}

impl Preset {
    pub fn name(&self) -> &'static str {
        match self {
            Preset::Asset { name, .. } | Preset::Manifest { name, .. } => name,
        }
    }

    pub fn tags(&self) -> &'static [&'static str] {
        match self {
            Preset::Asset { tags, .. } | Preset::Manifest { tags, .. } => tags,
        }
    }
}

impl fmt::Display for Preset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Preset::Asset {
                name, spec, tags, ..
            } => write!(f, "name={name}\ntags={}\n{spec}", tags.join(",")),
            Preset::Manifest { name, tags, .. } => {
                write!(f, "name={name}\ntags={}\nformat=c2pa", tags.join(","))
            }
        }
    }
}
