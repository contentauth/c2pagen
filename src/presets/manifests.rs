use std::{
    fs,
    io::{self, Cursor},
    path::Path,
};

use c2pa::{Builder, BuilderIntent, Ingredient, Signer, jumbf_io::load_jumbf_from_stream};
use image::{RgbImage, codecs::png::PngEncoder};

use crate::presets::{
    FormatSpec, MANIFEST_JSON, create_signer, sign_manifest_to_file, sign_to_file,
};

/// Signs with a basic manifest and no additional assertions or ingredients.
pub struct Simple;

impl Simple {
    pub fn sign(spec: &FormatSpec, src: &Path, dst: &Path) {
        sign_to_file(src, dst, spec.ext(), Self::manifest());
    }

    fn manifest() -> Builder {
        Builder::from_json(MANIFEST_JSON).unwrap()
    }

    fn indexed_manifest(index: u32) -> Builder {
        let mut builder = Self::manifest();
        builder.definition.claim_generator_info[0].insert("index", index);
        builder
    }
}

/// Signs with a manifest containing 100 custom assertions, each indexed.
pub struct WideAssertions;

impl WideAssertions {
    pub fn sign(dst: &Path) {
        sign_manifest_to_file(dst, Self::manifest());
    }

    fn manifest() -> Builder {
        let mut builder = Builder::from_json(MANIFEST_JSON).unwrap();
        for i in 0..100 {
            builder
                .add_assertion(
                    format!("custom.assertion.{i}"),
                    &serde_json::json!({ "index": i }),
                )
                .unwrap();
        }
        builder
    }
}

/// Signs with a manifest containing 100 independently signed ingredients, each indexed.
pub struct WideIngredients;

impl WideIngredients {
    pub fn sign(dst: &Path) {
        sign_manifest_to_file(dst, Self::manifest());
    }

    fn manifest() -> Builder {
        let signer = create_signer();
        let mut builder = Builder::from_json(MANIFEST_JSON).unwrap();
        for i in 0..100 {
            let asset = Simple::indexed_manifest(i)
                .sign(
                    &signer,
                    "application/c2pa",
                    &mut io::empty(),
                    &mut io::empty(),
                )
                .unwrap();
            let mut ingredient = Ingredient::from_memory("application/c2pa", &asset).unwrap();
            ingredient.set_title(format!("ingredient-{i}"));
            builder.add_ingredient(ingredient);
        }
        builder
    }
}

/// Signs with a 50-level deep ingredient chain, where each manifest wraps the previous as an ingredient.
pub struct DeepIngredients;

impl DeepIngredients {
    pub fn sign(dst: &Path) {
        sign_manifest_to_file(dst, Self::manifest());
    }

    fn manifest() -> Builder {
        let signer = create_signer();

        let mut asset = Simple::indexed_manifest(0)
            .sign(
                &signer,
                "application/c2pa",
                &mut io::empty(),
                &mut io::empty(),
            )
            .unwrap();

        // TODO: rayon thread's stack size is lower than the main thread, >95 manifests causes a stack overflow.
        for i in 1..49 {
            let mut ingredient = Ingredient::from_memory("application/c2pa", &asset).unwrap();
            ingredient.set_title(format!("ingredient-{i}"));
            let mut builder = Simple::indexed_manifest(i);
            builder.add_ingredient(ingredient);
            asset = builder
                .sign(
                    &signer,
                    "application/c2pa",
                    &mut io::empty(),
                    &mut io::empty(),
                )
                .unwrap();
        }

        let mut ingredient = Ingredient::from_memory("application/c2pa", &asset).unwrap();
        ingredient.set_title("ingredient-49");
        let mut builder = Simple::indexed_manifest(49);
        builder.add_ingredient(ingredient);
        builder
    }
}

/// Signs with an initial manifest then applies 49 update manifests in-place, resulting in 50 manifests in the store.
pub struct UpdateManifests;

impl UpdateManifests {
    pub fn sign(dst: &Path) {
        // Dummy PNG since c2pa-rs needs a real initial asset to hash for update manifests.
        let mut dummy_png = Vec::new();
        RgbImage::new(1, 1)
            .write_with_encoder(PngEncoder::new(&mut dummy_png))
            .unwrap();

        let signer = create_signer();
        let mut buf = Cursor::new(Vec::new());
        Simple::indexed_manifest(0)
            .sign(&signer, "png", &mut Cursor::new(&dummy_png), &mut buf)
            .unwrap();

        for i in 1..50 {
            let signer = create_signer();
            let mut next = Cursor::new(Vec::new());
            let mut builder = Simple::indexed_manifest(i);
            builder.set_intent(BuilderIntent::Update);
            builder
                .sign(
                    &signer,
                    "png",
                    &mut Cursor::new(buf.into_inner()),
                    &mut next,
                )
                .unwrap();
            buf = next;
        }

        let jumbf = load_jumbf_from_stream("png", &mut Cursor::new(buf.into_inner())).unwrap();
        fs::write(dst, jumbf).unwrap();
    }
}

/// Signs with a complete binary ingredient tree of depth 7 (255 total manifests).
pub struct BinaryIngredientTree;

impl BinaryIngredientTree {
    const DEPTH: u32 = 7;

    pub fn sign(dst: &Path) {
        let signer = create_signer();
        sign_manifest_to_file(dst, Self::build_root(Self::DEPTH, &signer));
    }

    fn build_root(depth: u32, signer: &dyn Signer) -> Builder {
        let mut builder = Builder::from_json(MANIFEST_JSON).unwrap();
        for side in ["left", "right"] {
            let child = Self::build_subtree(depth - 1, signer);
            let mut ingredient = Ingredient::from_memory("application/c2pa", &child).unwrap();
            ingredient.set_title(format!("{side}-{}", depth - 1));
            builder.add_ingredient(ingredient);
        }
        builder
    }

    fn build_subtree(depth: u32, signer: &dyn Signer) -> Vec<u8> {
        let mut builder = Builder::from_json(MANIFEST_JSON).unwrap();
        if depth > 0 {
            for side in ["left", "right"] {
                let child = Self::build_subtree(depth - 1, signer);
                let mut ingredient = Ingredient::from_memory("application/c2pa", &child).unwrap();
                ingredient.set_title(format!("{side}-{}", depth - 1));
                builder.add_ingredient(ingredient);
            }
        }
        builder
            .sign(
                signer,
                "application/c2pa",
                &mut io::empty(),
                &mut io::empty(),
            )
            .unwrap()
    }
}

/// Signs with a manifest containing a single custom assertion carrying ~1MB of CBOR-encoded data.
pub struct LargeCborAssertion;

impl LargeCborAssertion {
    pub fn sign(dst: &Path) {
        let mut builder = Builder::from_json(MANIFEST_JSON).unwrap();
        builder
            .add_assertion(
                "custom.large-cbor",
                &serde_json::json!({ "data": "x".repeat(1_024 * 1_024) }),
            )
            .unwrap();
        sign_manifest_to_file(dst, builder);
    }
}

/// Signs with a manifest containing a single custom assertion carrying ~1MB of JSON-encoded data.
pub struct LargeJsonAssertion;

impl LargeJsonAssertion {
    pub fn sign(dst: &Path) {
        let mut builder = Builder::from_json(MANIFEST_JSON).unwrap();
        builder
            .add_assertion_json(
                "custom.large-json",
                &serde_json::json!({ "data": "x".repeat(1_024 * 1_024) }),
            )
            .unwrap();
        sign_manifest_to_file(dst, builder);
    }
}
