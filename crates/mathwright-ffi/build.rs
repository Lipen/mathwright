//! Build script generating the C header for the Mathwright C ABI.

use std::env;
use std::path::PathBuf;

use cbindgen::{Config, ExportConfig, Language, Style};

fn main() {
    let crate_dir = match env::var("CARGO_MANIFEST_DIR") {
        Ok(value) => PathBuf::from(value),
        Err(_) => return,
    };
    let workspace_root = crate_dir.join("..").join("..");
    let headers = if workspace_root.join("Cargo.toml").exists() {
        vec![
            workspace_root.join("include").join("mathwright.h"),
            crate_dir.join("include").join("mathwright.h"),
        ]
    } else {
        let Some(out_dir) = env::var_os("OUT_DIR") else {
            return;
        };
        vec![PathBuf::from(out_dir).join("mathwright.h")]
    };
    let mut export = ExportConfig::default();
    export
        .rename
        .insert("mw_engine".to_string(), "mw_engine_t".to_string());
    export
        .rename
        .insert("mw_scene".to_string(), "mw_scene_t".to_string());
    let config = Config {
        language: Language::C,
        style: Style::Both,
        include_guard: Some("MATHWRIGHT_H".to_string()),
        cpp_compat: true,
        usize_is_size_t: true,
        export,
        ..Config::default()
    };
    println!("cargo:rerun-if-changed=src/lib.rs");
    println!("cargo:rerun-if-changed=build.rs");
    match cbindgen::Builder::new()
        .with_crate(crate_dir)
        .with_config(config)
        .generate()
    {
        Ok(bindings) => {
            for header in headers {
                if let Some(parent) = header.parent()
                    && let Err(error) = std::fs::create_dir_all(parent)
                {
                    println!("cargo:warning=cannot create include directory: {error}");
                    continue;
                }
                let _changed = bindings.write_to_file(&header);
            }
        }
        Err(error) => {
            println!("cargo:warning=cbindgen failed: {error}");
        }
    }
}
