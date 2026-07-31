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
    fs,
    io::{self, Cursor},
    path::Path,
};

use c2pa::{Builder, BuilderIntent, Signer, jumbf_io::load_jumbf_from_stream};
use image::{RgbImage, codecs::png::PngEncoder};

use crate::presets::{
    FormatSpec, MANIFEST_JSON, ManifestError, create_signer, sign_manifest_to_file, sign_to_file,
};

/// Signs with a basic manifest and no additional assertions or ingredients.
pub struct Simple;

impl Simple {
    pub fn sign(spec: &FormatSpec, src: &Path, dst: &Path) -> Result<(), ManifestError> {
        sign_to_file(src, dst, spec.ext(), Self::manifest()?)
    }

    fn manifest() -> Result<Builder, ManifestError> {
        Ok(Builder::default().with_definition(MANIFEST_JSON)?)
    }

    fn indexed_manifest(index: u32) -> Result<Builder, ManifestError> {
        let mut builder = Self::manifest()?;
        builder.definition.claim_generator_info[0].insert("index", index);
        Ok(builder)
    }
}

/// Signs with a manifest containing 100 custom assertions, each indexed.
pub struct WideAssertions;

impl WideAssertions {
    pub fn sign(dst: &Path) -> Result<(), ManifestError> {
        sign_manifest_to_file(dst, Self::manifest()?)
    }

    fn manifest() -> Result<Builder, ManifestError> {
        let mut builder = Builder::default().with_definition(MANIFEST_JSON)?;
        for i in 0..100 {
            builder.add_assertion(
                format!("custom.assertion.{i}"),
                &serde_json::json!({ "index": i }),
            )?;
        }
        Ok(builder)
    }
}

/// Signs with a manifest containing 100 independently signed ingredients, each indexed.
pub struct WideIngredients;

impl WideIngredients {
    pub fn sign(dst: &Path) -> Result<(), ManifestError> {
        sign_manifest_to_file(dst, Self::manifest()?)
    }

    fn manifest() -> Result<Builder, ManifestError> {
        let signer = create_signer();
        let mut builder = Builder::default().with_definition(MANIFEST_JSON)?;
        for i in 0..100 {
            let asset = Simple::indexed_manifest(i)?.sign(
                &signer,
                "application/c2pa",
                &mut io::empty(),
                &mut io::empty(),
            )?;
            builder
                .add_ingredient_from_stream("{}", "application/c2pa", &mut Cursor::new(&asset))?
                .set_title(format!("ingredient-{i}"));
        }
        Ok(builder)
    }
}

/// Signs with a 50-level deep ingredient chain, where each manifest wraps the previous as an ingredient.
pub struct DeepIngredients;

impl DeepIngredients {
    pub fn sign(dst: &Path) -> Result<(), ManifestError> {
        sign_manifest_to_file(dst, Self::manifest()?)
    }

    fn manifest() -> Result<Builder, ManifestError> {
        let signer = create_signer();

        let mut asset = Simple::indexed_manifest(0)?.sign(
            &signer,
            "application/c2pa",
            &mut io::empty(),
            &mut io::empty(),
        )?;

        // TODO: rayon thread's stack size is lower than the main thread, >95 manifests causes a stack overflow.
        for i in 1..49 {
            let mut builder = Simple::indexed_manifest(i)?;
            builder
                .add_ingredient_from_stream("{}", "application/c2pa", &mut Cursor::new(&asset))?
                .set_title(format!("ingredient-{i}"));
            asset = builder.sign(
                &signer,
                "application/c2pa",
                &mut io::empty(),
                &mut io::empty(),
            )?;
        }

        let mut builder = Simple::indexed_manifest(49)?;
        builder
            .add_ingredient_from_stream("{}", "application/c2pa", &mut Cursor::new(&asset))?
            .set_title("ingredient-49");
        Ok(builder)
    }
}

/// Signs with an initial manifest then applies 49 update manifests in-place, resulting in 50 manifests in the store.
pub struct UpdateManifests;

impl UpdateManifests {
    pub fn sign(dst: &Path) -> Result<(), ManifestError> {
        // Dummy PNG since c2pa-rs needs a real initial asset to hash for update manifests.
        let mut dummy_png = Vec::new();
        RgbImage::new(1, 1).write_with_encoder(PngEncoder::new(&mut dummy_png))?;

        let signer = create_signer();
        let mut buf = Cursor::new(Vec::new());
        Simple::indexed_manifest(0)?.sign(
            &signer,
            "png",
            &mut Cursor::new(&dummy_png),
            &mut buf,
        )?;

        for i in 1..50 {
            let signer = create_signer();
            let mut next = Cursor::new(Vec::new());
            let mut builder = Simple::indexed_manifest(i)?;
            builder.set_intent(BuilderIntent::Update);
            builder.sign(
                &signer,
                "png",
                &mut Cursor::new(buf.into_inner()),
                &mut next,
            )?;
            buf = next;
        }

        let jumbf = load_jumbf_from_stream("png", &mut Cursor::new(buf.into_inner()))?;
        fs::write(dst, jumbf)?;
        Ok(())
    }
}

/// Signs with a complete binary ingredient tree of depth 7 (255 total manifests).
pub struct BinaryIngredientTree;

impl BinaryIngredientTree {
    const DEPTH: u32 = 7;

    pub fn sign(dst: &Path) -> Result<(), ManifestError> {
        let signer = create_signer();
        sign_manifest_to_file(dst, Self::build_root(Self::DEPTH, &signer)?)
    }

    fn build_root(depth: u32, signer: &dyn Signer) -> Result<Builder, ManifestError> {
        let mut builder = Builder::default().with_definition(MANIFEST_JSON)?;
        for side in ["left", "right"] {
            let child = Self::build_subtree(depth - 1, signer)?;
            builder
                .add_ingredient_from_stream("{}", "application/c2pa", &mut Cursor::new(&child))?
                .set_title(format!("{side}-{}", depth - 1));
        }
        Ok(builder)
    }

    fn build_subtree(depth: u32, signer: &dyn Signer) -> Result<Vec<u8>, ManifestError> {
        let mut builder = Builder::default().with_definition(MANIFEST_JSON)?;
        if depth > 0 {
            for side in ["left", "right"] {
                let child = Self::build_subtree(depth - 1, signer)?;
                builder
                    .add_ingredient_from_stream("{}", "application/c2pa", &mut Cursor::new(&child))?
                    .set_title(format!("{side}-{}", depth - 1));
            }
        }
        Ok(builder.sign(
            signer,
            "application/c2pa",
            &mut io::empty(),
            &mut io::empty(),
        )?)
    }
}

/// Signs with a manifest containing a single custom assertion carrying ~1MB of CBOR-encoded data.
pub struct LargeCborAssertion;

impl LargeCborAssertion {
    pub fn sign(dst: &Path) -> Result<(), ManifestError> {
        let mut builder = Builder::default().with_definition(MANIFEST_JSON)?;
        builder.add_assertion(
            "custom.large-cbor",
            &serde_json::json!({ "data": "x".repeat(1_024 * 1_024) }),
        )?;
        sign_manifest_to_file(dst, builder)
    }
}

/// Signs with a manifest containing a single custom assertion carrying ~1MB of JSON-encoded data.
pub struct LargeJsonAssertion;

impl LargeJsonAssertion {
    pub fn sign(dst: &Path) -> Result<(), ManifestError> {
        let mut builder = Builder::default().with_definition(MANIFEST_JSON)?;
        builder.add_assertion_json(
            "custom.large-json",
            &serde_json::json!({ "data": "x".repeat(1_024 * 1_024) }),
        )?;
        sign_manifest_to_file(dst, builder)
    }
}
