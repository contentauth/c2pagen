use crate::presets::FormatSpec;
use crate::presets::{
    Preset,
    manifests::{DeepIngredients, Simple, UpdateManifests, WideAssertions, WideIngredients},
};

pub const PRESETS: &[Preset] = &[
    Preset {
        name: "wide-assertions",
        manifest: Some(WideAssertions::sign),
        gen_unsigned: false,
        spec: FormatSpec::Svg {
            width: 1_024,
            height: 1_024,
        },
    },
    Preset {
        name: "wide-ingredients",
        manifest: Some(WideIngredients::sign),
        gen_unsigned: false,
        spec: FormatSpec::Svg {
            width: 1_024,
            height: 1_024,
        },
    },
    // Preset {
    //     name: "deep-ingredients",
    //     manifest: Some(DeepIngredients::sign),
    //     gen_unsigned: false,
    //     spec: FormatSpec::Svg {
    //         width: 1_024,
    //         height: 1_024,
    //     },
    // },
    // Preset {
    //     name: "update-manifests",
    //     manifest: Some(UpdateManifests::sign),
    //     gen_unsigned: false,
    //     spec: FormatSpec::Svg {
    //         width: 1_024,
    //         height: 1_024,
    //     },
    // },
    Preset {
        name: "small-png",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Png {
            width: 1_024,
            height: 1_024,
        },
    },
    Preset {
        name: "small-gif",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Gif {
            width: 870,
            height: 870,
        },
    },
    Preset {
        name: "small-tiff",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Tiff {
            width: 1_024,
            height: 1_024,
        },
    },
    Preset {
        name: "small-svg",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Svg {
            width: 4_096,
            height: 4_096,
        },
    },
    Preset {
        name: "small-wav",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Wav {
            target_bytes: 1_024 * 1_024,
        },
    },
    Preset {
        name: "small-mp3",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Mp3 {
            target_bytes: 1_024 * 1_024,
        },
    },
    Preset {
        name: "small-mp4",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Mp4 {
            target_bytes: 1_024 * 1_024,
        },
    },
    Preset {
        name: "small-jpg",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Jpeg {
            width: 810,
            height: 810,
        },
    },
    Preset {
        name: "medium-png",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Png {
            width: 10_240,
            height: 10_240,
        },
    },
    Preset {
        name: "medium-gif",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Gif {
            width: 8_720,
            height: 8_720,
        },
    },
    Preset {
        name: "medium-tiff",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Tiff {
            width: 10_240,
            height: 10_240,
        },
    },
    Preset {
        name: "medium-svg",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Svg {
            width: 40_968,
            height: 40_968,
        },
    },
    Preset {
        name: "medium-wav",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Wav {
            target_bytes: 10_240 * 10_240,
        },
    },
    Preset {
        name: "medium-mp3",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Mp3 {
            target_bytes: 10_240 * 10_240,
        },
    },
    Preset {
        name: "medium-mp4",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Mp4 {
            target_bytes: 100 * 1_024 * 1_024,
        },
    },
    Preset {
        name: "medium-jpg",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Jpeg {
            width: 8_140,
            height: 8_140,
        },
    },
    Preset {
        name: "large-png",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Png {
            width: 32_768,
            height: 32_768,
        },
    },
    Preset {
        name: "large-gif",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Gif {
            width: 27_850,
            height: 27_850,
        },
    },
    Preset {
        name: "large-tiff",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Tiff {
            width: 32_768,
            height: 32_768,
        },
    },
    Preset {
        name: "large-svg",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Svg {
            width: 131_072,
            height: 131_072,
        },
    },
    Preset {
        name: "large-wav",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Wav {
            target_bytes: 1_024 * 1_024 * 1_024,
        },
    },
    Preset {
        name: "large-mp3",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Mp3 {
            target_bytes: 1_024 * 1_024 * 1_024,
        },
    },
    Preset {
        name: "large-mp4",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Mp4 {
            target_bytes: 1_024 * 1_024 * 1_024,
        },
    },
    Preset {
        name: "large-jpg",
        manifest: Some(Simple::sign),
        gen_unsigned: true,
        spec: FormatSpec::Jpeg {
            width: 26_000,
            height: 26_000,
        },
    },
];
