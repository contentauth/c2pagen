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

use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    process,
};

use clap::{Parser, Subcommand};
use ffmpeg_next as ffmpeg;
use miette::Diagnostic;
use rayon::prelude::*;
use thiserror::Error;

mod formats;
mod presets;

use formats::{FormatError, gif, jpeg, mp3, mp4, png, svg, tiff, wav};
use presets::{FormatSpec, ManifestError, PRESETS, Preset};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Generate one or more presets.
    Generate {
        /// Names of presets to generate (e.g. `small-gif medium-gif`). Omit to generate all.
        presets: Vec<String>,

        /// Output directory.
        #[arg(short, long)]
        output: PathBuf,

        /// Filter to presets with all of the given tags.
        #[arg(short, long)]
        tag: Vec<String>,

        /// Continue generating remaining presets if one fails, then report all failures.
        #[arg(long)]
        no_fail_fast: bool,
    },
    /// List available presets. Pass names to show their details.
    List {
        /// Preset names to inspect (e.g. `small-gif medium-gif`).
        presets: Vec<String>,

        /// Filter to presets with all of the given tags.
        #[arg(short, long)]
        tag: Vec<String>,
    },
}

fn resolve_presets(names: &[String], tags: &[String]) -> Result<Vec<&'static Preset>, Error> {
    let all_names: HashSet<&str> = PRESETS.iter().map(|preset| preset.name()).collect();
    for name in names {
        if !all_names.contains(name.as_str()) {
            return Err(Error::UnknownPreset { name: name.clone() });
        }
    }

    let all_tags: HashSet<&str> = PRESETS
        .iter()
        .flat_map(|preset| preset.tags().iter().copied())
        .collect();
    for tag in tags {
        if !all_tags.contains(tag.as_str()) {
            return Err(Error::UnknownTag { tag: tag.clone() });
        }
    }

    Ok(PRESETS
        .iter()
        .filter(|preset| names.is_empty() || names.iter().any(|name| name == preset.name()))
        .filter(|preset| tags.iter().all(|tag| preset.tags().contains(&tag.as_str())))
        .collect())
}

fn generate_to(spec: &FormatSpec, path: &Path) -> Result<(), FormatError> {
    match spec {
        FormatSpec::Jpeg { width, height } => jpeg::generate(path, *width, *height),
        FormatSpec::Png { width, height } => png::generate(path, *width, *height),
        FormatSpec::Gif { width, height } => gif::generate(path, *width, *height),
        FormatSpec::Tiff { width, height } => tiff::generate(path, *width, *height),
        FormatSpec::Svg { width, height } => svg::generate(path, *width, *height),
        FormatSpec::Wav { target_bytes } => wav::generate(path, *target_bytes),
        FormatSpec::Mp3 { target_bytes } => mp3::generate(path, *target_bytes),
        FormatSpec::Mp4 { target_bytes } => mp4::generate(path, *target_bytes),
    }
}

fn generate_preset(output_dir: &Path, preset: &Preset) -> Result<(), GenerationError> {
    let name = preset.name();

    match preset {
        Preset::Manifest { sign, .. } => {
            let dst = output_dir.join(format!("{name}-signed.c2pa"));
            if dst.exists() {
                eprintln!("{name}: already exists, skipping");
                return Ok(());
            }

            eprintln!("{name}: generating...");

            sign(&dst)?;
        }
        Preset::Asset {
            spec,
            sign,
            keep_unsigned,
            ..
        } => {
            let ext = spec.ext();

            let expected_output = if sign.is_some() {
                output_dir.join(format!("{name}-signed.{ext}"))
            } else {
                output_dir.join(format!("{name}.{ext}"))
            };

            if expected_output.exists() {
                eprintln!("{name}: already exists, skipping");
                return Ok(());
            }

            eprintln!("{name}: generating...");

            let signed_dst = output_dir.join(format!("{name}-signed.{ext}"));
            if !keep_unsigned && let Some(sign_fn) = sign {
                let tmp = tempfile::Builder::new()
                    .suffix(&format!(".{ext}"))
                    .tempfile()
                    .map_err(FormatError::from)?;

                generate_to(spec, tmp.path())?;

                sign_fn(spec, tmp.path(), &signed_dst)?;
            } else {
                let src = output_dir.join(format!("{name}.{ext}"));

                generate_to(spec, &src)?;

                if let Some(sign_fn) = sign {
                    sign_fn(spec, &src, &signed_dst)?;
                }
            }
        }
    }

    eprintln!("{name}: done");
    Ok(())
}

fn run() -> Result<(), Error> {
    let cli = Cli::parse();

    match cli.command {
        Command::List { presets, tag } => {
            let targets = resolve_presets(&presets, &tag)?;
            if presets.is_empty() {
                for preset in targets {
                    println!("{}", preset.name());
                }
            } else {
                for preset in targets {
                    println!("{preset}");
                }
            }
            Ok(())
        }

        Command::Generate {
            presets,
            output,
            tag,
            no_fail_fast,
        } => {
            fs::create_dir_all(&output).map_err(Error::OutputDir)?;
            ffmpeg::init().map_err(Error::FfmpegInit)?;
            ffmpeg::util::log::set_level(ffmpeg::util::log::Level::Warning);

            let targets = resolve_presets(&presets, &tag)?;
            let failures = if no_fail_fast {
                targets
                    .par_iter()
                    .filter_map(|preset| {
                        generate_preset(&output, preset)
                            .map_err(|source| PresetError {
                                name: preset.name(),
                                source,
                            })
                            .err()
                    })
                    .collect()
            } else {
                match targets.par_iter().try_for_each(|preset| {
                    generate_preset(&output, preset).map_err(|source| PresetError {
                        name: preset.name(),
                        source,
                    })
                }) {
                    Ok(()) => Vec::new(),
                    Err(err) => vec![err],
                }
            };

            if failures.is_empty() {
                Ok(())
            } else {
                Err(Error::Presets { failures })
            }
        }
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{:?}", miette::Report::new(err));
        process::exit(1);
    }
}

/// Generating a single output failed, either while producing the asset or signing the manifest.
#[derive(Debug, Error, Diagnostic)]
pub enum GenerationError {
    /// Generating the image, video, or audio asset failed.
    #[error("asset generation failed")]
    #[diagnostic(code(c2pagen::asset_generation))]
    Asset(
        #[from]
        #[diagnostic_source]
        FormatError,
    ),

    /// Building or signing the C2PA manifest failed.
    #[error("manifest generation failed")]
    #[diagnostic(code(c2pagen::manifest_generation))]
    Manifest(
        #[from]
        #[diagnostic_source]
        ManifestError,
    ),
}

/// Wraps a [`GenerationError`] with the name of the preset that failed.
#[derive(Debug, Error, Diagnostic)]
#[error("preset `{name}` failed")]
#[diagnostic(code(c2pagen::preset))]
pub struct PresetError {
    name: &'static str,
    #[source]
    #[diagnostic_source]
    source: GenerationError,
}

/// The top-level error.
#[derive(Debug, Error, Diagnostic)]
pub enum Error {
    #[error("unknown preset `{name}`")]
    #[diagnostic(
        code(c2pagen::unknown_preset),
        help("run `c2pagen list` to see all options")
    )]
    UnknownPreset { name: String },

    #[error("unknown tag `{tag}`")]
    #[diagnostic(
        code(c2pagen::unknown_tag),
        help("run `c2pagen list <preset>` to see tags")
    )]
    UnknownTag { tag: String },

    #[error("failed to create output directory")]
    #[diagnostic(code(c2pagen::output_dir))]
    OutputDir(#[source] std::io::Error),

    #[error("failed to initialize ffmpeg")]
    #[diagnostic(code(c2pagen::ffmpeg_init))]
    FfmpegInit(#[source] ffmpeg::Error),

    #[error("one or more presets failed to generate")]
    #[diagnostic(code(c2pagen::presets))]
    Presets {
        #[related]
        failures: Vec<PresetError>,
    },
}
