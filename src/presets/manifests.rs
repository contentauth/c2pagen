use std::{
    fs::{self, File},
    io::{self, Cursor},
    path::Path,
};

use c2pa::{Builder, BuilderIntent, Ingredient};

use crate::presets::{FormatSpec, MANIFEST_JSON, create_signer, sign_to_file};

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
    pub fn sign(spec: &FormatSpec, src: &Path, dst: &Path) {
        sign_to_file(src, dst, spec.ext(), Self::manifest());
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
    pub fn sign(spec: &FormatSpec, src: &Path, dst: &Path) {
        sign_to_file(src, dst, spec.ext(), Self::manifest());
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

/// Signs with a 100-level deep ingredient chain, where each manifest wraps the previous as an ingredient.
pub struct DeepIngredients;

impl DeepIngredients {
    pub fn sign(spec: &FormatSpec, src: &Path, dst: &Path) {
        sign_to_file(src, dst, spec.ext(), Self::manifest());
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
        for i in 1..95 {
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
        ingredient.set_title("ingredient-99");
        let mut builder = Simple::indexed_manifest(99);
        builder.add_ingredient(ingredient);
        builder
    }
}

/// Signs with an initial manifest then applies 99 update manifests in-place, resulting in 100 manifests in the store.
pub struct UpdateManifests;

impl UpdateManifests {
    pub fn sign(spec: &FormatSpec, src: &Path, dst: &Path) {
        let signer = create_signer();
        let mut buf = Cursor::new(Vec::new());
        Simple::indexed_manifest(0)
            .sign(&signer, spec.ext(), &mut File::open(src).unwrap(), &mut buf)
            .unwrap();

        for i in 1..100 {
            let signer = create_signer();
            let mut next = Cursor::new(Vec::new());
            let mut builder = Simple::indexed_manifest(i);
            builder.set_intent(BuilderIntent::Update);
            builder
                .sign(
                    &signer,
                    spec.ext(),
                    &mut Cursor::new(buf.into_inner()),
                    &mut next,
                )
                .unwrap();
            buf = next;
        }

        fs::write(dst, buf.into_inner()).unwrap();
    }
}
