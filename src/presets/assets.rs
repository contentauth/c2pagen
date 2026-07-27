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
        tags: &["complex"],
        sign: WideAssertions::sign,
    },
    Preset::Manifest {
        name: "wide-ingredients",
        tags: &["complex"],
        sign: WideIngredients::sign,
    },
    Preset::Manifest {
        name: "deep-ingredients",
        tags: &["complex"],
        sign: DeepIngredients::sign,
    },
    Preset::Manifest {
        name: "update-manifests",
        tags: &["complex"],
        sign: UpdateManifests::sign,
    },
    Preset::Manifest {
        name: "binary-ingredient-tree",
        tags: &["complex"],
        sign: BinaryIngredientTree::sign,
    },
    Preset::Manifest {
        name: "large-cbor-assertion",
        tags: &["complex"],
        sign: LargeCborAssertion::sign,
    },
    Preset::Manifest {
        name: "large-json-assertion",
        tags: &["complex"],
        sign: LargeJsonAssertion::sign,
    },
    Preset::Asset {
        name: "small-png",
        tags: &["png", "small"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Png {
            width: 1_024,
            height: 1_024,
        },
    },
    Preset::Asset {
        name: "small-gif",
        tags: &["gif", "small"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Gif {
            width: 870,
            height: 870,
        },
    },
    Preset::Asset {
        name: "small-tiff",
        tags: &["tiff", "small"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Tiff {
            width: 1_024,
            height: 1_024,
        },
    },
    Preset::Asset {
        name: "small-svg",
        tags: &["svg", "small"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Svg {
            width: 4_096,
            height: 4_096,
        },
    },
    Preset::Asset {
        name: "small-wav",
        tags: &["wav", "small"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Wav {
            target_bytes: 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "small-mp3",
        tags: &["mp3", "small"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Mp3 {
            target_bytes: 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "small-mp4",
        tags: &["mp4", "small"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Mp4 {
            target_bytes: 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "small-jpg",
        tags: &["jpeg", "small"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Jpeg {
            width: 810,
            height: 810,
        },
    },
    Preset::Asset {
        name: "medium-png",
        tags: &["png", "medium"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Png {
            width: 10_240,
            height: 10_240,
        },
    },
    Preset::Asset {
        name: "medium-gif",
        tags: &["gif", "medium"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Gif {
            width: 8_720,
            height: 8_720,
        },
    },
    Preset::Asset {
        name: "medium-tiff",
        tags: &["tiff", "medium"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Tiff {
            width: 10_240,
            height: 10_240,
        },
    },
    Preset::Asset {
        name: "medium-svg",
        tags: &["svg", "medium"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Svg {
            width: 40_968,
            height: 40_968,
        },
    },
    Preset::Asset {
        name: "medium-wav",
        tags: &["wav", "medium"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Wav {
            target_bytes: 10_240 * 10_240,
        },
    },
    Preset::Asset {
        name: "medium-mp3",
        tags: &["mp3", "medium"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Mp3 {
            target_bytes: 10_240 * 10_240,
        },
    },
    Preset::Asset {
        name: "medium-mp4",
        tags: &["mp4", "medium"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Mp4 {
            target_bytes: 100 * 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "medium-jpg",
        tags: &["jpeg", "medium"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Jpeg {
            width: 8_140,
            height: 8_140,
        },
    },
    Preset::Asset {
        name: "large-png",
        tags: &["png", "large"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Png {
            width: 32_768,
            height: 32_768,
        },
    },
    Preset::Asset {
        name: "large-gif",
        tags: &["gif", "large"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Gif {
            width: 27_850,
            height: 27_850,
        },
    },
    Preset::Asset {
        name: "large-tiff",
        tags: &["tiff", "large"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Tiff {
            width: 32_768,
            height: 32_768,
        },
    },
    Preset::Asset {
        name: "large-svg",
        tags: &["svg", "large"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Svg {
            width: 131_072,
            height: 131_072,
        },
    },
    Preset::Asset {
        name: "large-wav",
        tags: &["wav", "large"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Wav {
            target_bytes: 1_024 * 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "large-mp3",
        tags: &["mp3", "large"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Mp3 {
            target_bytes: 1_024 * 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "large-mp4",
        tags: &["mp4", "large"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Mp4 {
            target_bytes: 1_024 * 1_024 * 1_024,
        },
    },
    Preset::Asset {
        name: "large-jpg",
        tags: &["jpeg", "large"],
        sign: Some(Simple::sign),
        keep_unsigned: true,
        spec: FormatSpec::Jpeg {
            width: 26_000,
            height: 26_000,
        },
    },
];
