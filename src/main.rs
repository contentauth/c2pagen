use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    process,
};

use clap::{Parser, Subcommand};
use ffmpeg_next as ffmpeg;
use rayon::prelude::*;

mod formats;
mod presets;

use formats::{gif, jpeg, mp3, mp4, png, svg, tiff, wav};
use presets::{FormatSpec, PRESETS, Preset};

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
        /// Names of presets to generate (e.g. "small-gif medium-gif"). Omit to generate all.
        presets: Vec<String>,

        /// Output directory.
        #[arg(short, long)]
        output: PathBuf,

        /// Filter to presets with all of the given tags (e.g. `-t jpeg -t small`).
        #[arg(short, long)]
        tag: Vec<String>,
    },
    /// List available presets. Pass names to show their details.
    List {
        /// Preset names to inspect (e.g. "small-gif medium-gif").
        presets: Vec<String>,

        /// Filter to presets with all of the given tags.
        #[arg(short, long)]
        tag: Vec<String>,
    },
}

fn resolve_presets(names: &[String], tags: &[String]) -> Vec<&'static Preset> {
    let all_names: HashSet<&str> = PRESETS.iter().map(|p| p.name()).collect();
    for name in names {
        if !all_names.contains(name.as_str()) {
            eprintln!("Unknown preset '{name}'. Run `c2pagen list` to see all options.");
            process::exit(1);
        }
    }

    let all_tags: HashSet<&str> = PRESETS
        .iter()
        .flat_map(|preset| preset.tags().iter().copied())
        .collect();
    for tag in tags {
        if !all_tags.contains(tag.as_str()) {
            eprintln!("Unknown tag '{tag}'. Run `c2pagen list <preset>` to see tags.");
            process::exit(1);
        }
    }

    PRESETS
        .iter()
        .filter(|preset| names.is_empty() || names.iter().any(|name| name == preset.name()))
        .filter(|preset| tags.iter().all(|tag| preset.tags().contains(&tag.as_str())))
        .collect()
}

fn generate_to(spec: &FormatSpec, path: &Path) {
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

fn generate_preset(output_dir: &Path, preset: &Preset) {
    let name = preset.name();

    match preset {
        Preset::Manifest { sign, .. } => {
            let dst = output_dir.join(format!("{name}-signed.c2pa"));
            if dst.exists() {
                eprintln!("{name}: already exists, skipping");
                return;
            }
            eprintln!("{name}: generating...");
            sign(&dst);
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
                return;
            }
            eprintln!("{name}: generating...");
            let signed_dst = output_dir.join(format!("{name}-signed.{ext}"));
            if !keep_unsigned && let Some(sign_fn) = sign {
                let tmp = tempfile::Builder::new()
                    .suffix(&format!(".{ext}"))
                    .tempfile()
                    .unwrap();
                generate_to(spec, tmp.path());
                sign_fn(spec, tmp.path(), &signed_dst);
            } else {
                let src = output_dir.join(format!("{name}.{ext}"));
                generate_to(spec, &src);
                if let Some(sign_fn) = sign {
                    sign_fn(spec, &src, &signed_dst);
                }
            }
        }
    }

    eprintln!("{name}: done");
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::List { presets, tag } => {
            let targets = resolve_presets(&presets, &tag);
            if presets.is_empty() {
                for p in targets {
                    println!("{}", p.name());
                }
            } else {
                for p in targets {
                    println!("{p}");
                }
            }
        }

        Command::Generate {
            presets,
            output,
            tag,
        } => {
            fs::create_dir_all(&output).unwrap();
            ffmpeg::init().unwrap();
            ffmpeg::util::log::set_level(ffmpeg::util::log::Level::Warning);

            resolve_presets(&presets, &tag)
                .par_iter()
                .for_each(|preset| generate_preset(&output, preset));
        }
    }
}
