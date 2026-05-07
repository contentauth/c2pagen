use crate::presets::{
    FormatSpec, Preset,
    manifests::{
        BinaryIngredientTree, DeepIngredients, LargeCborAssertion, LargeJsonAssertion, Simple,
        UpdateManifests, WideAssertions, WideIngredients,
    },
};

pub const PRESETS: &[Preset] = &[
    Preset::Manifest {
        name: "wide-assertions",
        sign: WideAssertions::sign,
    },
    Preset::Manifest {
        name: "wide-ingredients",
        sign: WideIngredients::sign,
    },
    Preset::Manifest {
        name: "deep-ingredients",
        sign: DeepIngredients::sign,
    },
    Preset::Manifest {
        name: "update-manifests",
        sign: UpdateManifests::sign,
    },
    Preset::Manifest {
        name: "binary-ingredient-tree",
        sign: BinaryIngredientTree::sign,
    },
    Preset::Manifest {
        name: "large-cbor-assertion",
        sign: LargeCborAssertion::sign,
    },
    Preset::Manifest {
        name: "large-json-assertion",
        sign: LargeJsonAssertion::sign,
    },
    Preset::Asset {
        name: "small-png",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Png {
            width: 1_024,
            height: 1_024,
        },
    },
    Preset::Asset {
        name: "small-gif",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Gif {
            width: 870,
            height: 870,
        },
    },
    Preset::Asset {
        name: "small-tiff",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Tiff {
            width: 1_024,
            height: 1_024,
        },
    },
    Preset::Asset {
        name: "small-svg",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Svg {
            width: 4_096,
            height: 4_096,
        },
    },
    Preset::Asset {
        name: "small-wav",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Wav {
            target_bytes: 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "small-mp3",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Mp3 {
            target_bytes: 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "small-mp4",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Mp4 {
            target_bytes: 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "small-jpg",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Jpeg {
            width: 810,
            height: 810,
        },
    },
    Preset::Asset {
        name: "medium-png",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Png {
            width: 10_240,
            height: 10_240,
        },
    },
    Preset::Asset {
        name: "medium-gif",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Gif {
            width: 8_720,
            height: 8_720,
        },
    },
    Preset::Asset {
        name: "medium-tiff",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Tiff {
            width: 10_240,
            height: 10_240,
        },
    },
    Preset::Asset {
        name: "medium-svg",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Svg {
            width: 40_968,
            height: 40_968,
        },
    },
    Preset::Asset {
        name: "medium-wav",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Wav {
            target_bytes: 10_240 * 10_240,
        },
    },
    Preset::Asset {
        name: "medium-mp3",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Mp3 {
            target_bytes: 10_240 * 10_240,
        },
    },
    Preset::Asset {
        name: "medium-mp4",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Mp4 {
            target_bytes: 100 * 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "medium-jpg",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Jpeg {
            width: 8_140,
            height: 8_140,
        },
    },
    Preset::Asset {
        name: "large-png",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Png {
            width: 32_768,
            height: 32_768,
        },
    },
    Preset::Asset {
        name: "large-gif",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Gif {
            width: 27_850,
            height: 27_850,
        },
    },
    Preset::Asset {
        name: "large-tiff",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Tiff {
            width: 32_768,
            height: 32_768,
        },
    },
    Preset::Asset {
        name: "large-svg",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Svg {
            width: 131_072,
            height: 131_072,
        },
    },
    Preset::Asset {
        name: "large-wav",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Wav {
            target_bytes: 1_024 * 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "large-mp3",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Mp3 {
            target_bytes: 1_024 * 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "large-mp4",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Mp4 {
            target_bytes: 1_024 * 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "large-jpg",
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Jpeg {
            width: 26_000,
            height: 26_000,
        },
    },
];
