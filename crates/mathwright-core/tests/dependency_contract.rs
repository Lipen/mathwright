//! Automatic checks for the canonical Math IR dependency boundaries.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "..", ".."].iter().collect()
}

fn read(relative: &str) -> String {
    let path = workspace_root().join(relative);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

fn crate_manifest(crate_name: &str) -> String {
    read(&format!("crates/{crate_name}/Cargo.toml"))
}

fn dependency_section(manifest: &str) -> &str {
    manifest
        .split("[dependencies]")
        .nth(1)
        .unwrap_or("")
        .split('[')
        .next()
        .unwrap_or("")
}

fn assert_no_dependency(manifest: &str, name: &str) {
    let dependencies = dependency_section(manifest);
    let needle = format!("{name} =");
    assert!(
        !dependencies
            .lines()
            .any(|line| line.trim_start().starts_with(&needle)),
        "unexpected dependency {name}"
    );
}

#[test]
fn canonical_ir_has_no_engine_or_platform_dependencies() {
    let manifest = crate_manifest("mathwright-ir");
    for forbidden in [
        "mathwright-core",
        "mathwright-font",
        "mathwright-model",
        "mathwright-scene",
        "mathwright-render",
        "mathwright-svg",
        "mathwright-pdf",
        "mathwright-ffi",
        "mathwright-wasm",
        "mathwright-ohos",
    ] {
        assert_no_dependency(&manifest, forbidden);
    }
}

#[test]
fn virtual_model_depends_only_on_ir_and_serialization() {
    let manifest = crate_manifest("mathwright-model");
    for forbidden in [
        "mathwright-core",
        "mathwright-font",
        "mathwright-scene",
        "mathwright-render",
        "mathwright-svg",
        "mathwright-pdf",
        "mathwright-ffi",
        "mathwright-wasm",
        "mathwright-ohos",
    ] {
        assert_no_dependency(&manifest, forbidden);
    }
    let dependencies = dependency_section(&manifest);
    assert!(dependencies.contains("mathwright-ir"));
    assert!(dependencies.contains("serde"));
}

#[test]
fn font_layer_does_not_depend_on_core_or_platforms() {
    let manifest = crate_manifest("mathwright-font");
    for forbidden in [
        "mathwright-core",
        "mathwright-render",
        "mathwright-svg",
        "mathwright-pdf",
        "mathwright-ffi",
        "mathwright-wasm",
        "mathwright-ohos",
    ] {
        assert_no_dependency(&manifest, forbidden);
    }
    let dependencies = dependency_section(&manifest);
    assert!(dependencies.contains("read-fonts"));
    assert!(dependencies.contains("skrifa"));
    assert!(dependencies.contains("harfrust"));
    assert!(dependencies.contains("mathwright-ir"));
    assert_no_dependency(&manifest, "mathwright-model");
}

#[test]
fn core_does_not_depend_on_backends_or_platform_adapters() {
    let manifest = crate_manifest("mathwright-core");
    for forbidden in [
        "mathwright-render",
        "mathwright-svg",
        "mathwright-pdf",
        "mathwright-raster",
        "mathwright-ffi",
        "mathwright-wasm",
        "mathwright-ohos",
        "mathwright-cli",
    ] {
        assert_no_dependency(&manifest, forbidden);
    }
    let dependencies = dependency_section(&manifest);
    assert!(dependencies.contains("mathwright-ir"));
    assert!(dependencies.contains("mathwright-model"));
    assert!(dependencies.contains("mathwright-font"));
    assert!(dependencies.contains("mathwright-scene"));
}

#[test]
fn layout_and_model_modules_do_not_import_tex_parser() {
    for file in [
        "crates/mathwright-core/src/layout/mod.rs",
        "crates/mathwright-core/src/layout/model.rs",
        "crates/mathwright-core/src/layout/fraction.rs",
        "crates/mathwright-core/src/layout/radical.rs",
        "crates/mathwright-core/src/layout/delim.rs",
        "crates/mathwright-core/src/layout/accent.rs",
        "crates/mathwright-core/src/layout/environment.rs",
        "crates/mathwright-core/src/layout/misc.rs",
    ] {
        let source = read(file);
        assert!(
            !source.contains("crate::parser"),
            "{file} must not import the TeX parser"
        );
    }
}

#[test]
fn core_frontend_is_separated_from_public_ir_schema() {
    let canonical = read("crates/mathwright-core/src/canonical.rs");
    assert!(canonical.contains("mathwright_input"));
    let input_manifest = crate_manifest("mathwright-input");
    for forbidden in [
        "mathwright-core",
        "mathwright-font",
        "mathwright-model",
        "mathwright-scene",
        "mathwright-render",
        "mathwright-svg",
        "mathwright-raster",
        "mathwright-pdf",
        "mathwright-ffi",
        "mathwright-wasm",
        "mathwright-ohos",
        "mathwright-cli",
    ] {
        assert_no_dependency(&input_manifest, forbidden);
    }
    let dependencies = dependency_section(&input_manifest);
    assert!(dependencies.contains("mathwright-ir"));
    assert!(dependencies.contains("serde"));
    assert!(dependencies.contains("serde_json"));
    let ir_manifest = crate_manifest("mathwright-ir");
    assert_no_dependency(&ir_manifest, "mathwright-core");
    assert_no_dependency(&ir_manifest, "mathwright-input");
}

#[test]
fn public_facade_re_exports_only_the_leaf_color_type_from_scene() {
    let facade = read("src/lib.rs");
    for forbidden in [
        "mathwright_scene::Scene",
        "mathwright_scene::SceneItem",
        "mathwright_scene::SceneGroup",
        "mathwright_scene::GlyphItem",
        "mathwright_scene::RuleItem",
        "mathwright_scene::PathItem",
        "mathwright_scene::PathCmd",
        "mathwright_scene::SceneFormat",
        "mathwright_scene::serialize",
        "mathwright_scene::deserialize",
        "mathwright_scene::{",
    ] {
        assert!(
            !facade.contains(forbidden),
            "facade must not export {forbidden}"
        );
    }
    assert!(facade.contains("pub use mathwright_scene::Color"));
    assert!(facade.contains("MathIrDocument"));
    assert!(facade.contains("VirtualModel"));
}
