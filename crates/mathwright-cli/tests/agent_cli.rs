//! Agent-first CLI contract and artifact tests.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

struct TestDir(PathBuf);

impl TestDir {
    fn new(prefix: &str) -> Self {
        let index = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "mathwright-{prefix}-{}-{index}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mathwright"))
        .args(args)
        .output()
        .unwrap()
}

fn stdout_json(output: &Output) -> Value {
    let text = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("stdout is not JSON: {error}\n{text}"))
}

#[test]
fn version_parse_validate_inspect_and_measure_use_envelopes() {
    let version = run(&["version", "--json"]);
    assert!(version.status.success());
    let version = stdout_json(&version);
    assert_eq!(version["schema_version"], "agent-response/1");
    assert_eq!(version["ok"], true);
    assert_eq!(version["result"]["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(version["result"]["schemas"]["math_ir"], "math-ir/1");
    assert_eq!(version["result"]["schemas"]["omml"], "omml-subset/1");
    assert_eq!(version["result"]["schemas"]["diagnostic"], "diagnostic/1");
    assert_eq!(
        version["result"]["schemas"]["measurements"],
        "measurements/1"
    );

    let parsed = run(&["parse", "\\frac{a}{b}", "--json"]);
    assert!(parsed.status.success());
    let parsed = stdout_json(&parsed);
    assert_eq!(parsed["ok"], true);
    assert_eq!(parsed["result"]["document"]["schema_version"], "math-ir/1");
    assert_eq!(parsed["result"]["format"], "tex");

    let omml = run(&[
        "parse",
        "<m:oMath xmlns:m=\"http://schemas.openxmlformats.org/officeDocument/2006/math\"><m:r><m:t>x</m:t></m:r></m:oMath>",
        "--format",
        "omml",
        "--json",
    ]);
    assert!(omml.status.success());
    let omml = stdout_json(&omml);
    assert_eq!(omml["ok"], true);
    assert_eq!(omml["result"]["format"], "omml");
    assert_eq!(
        omml["result"]["document"]["metadata"]["input_format"],
        "omml"
    );

    let invalid = run(&["parse", "\\frac{", "--json"]);
    assert_eq!(invalid.status.code(), Some(1));
    let invalid = stdout_json(&invalid);
    assert_eq!(invalid["ok"], false);
    assert_eq!(invalid["diagnostics"][0]["code"], "parse");
    assert_eq!(invalid["diagnostics"][0]["stage"], "input");
    assert_eq!(invalid["diagnostics"][0]["span"]["start"], 5);

    let valid = run(&["validate", "x+1", "--json"]);
    assert!(valid.status.success());
    let valid = stdout_json(&valid);
    assert_eq!(valid["ok"], true);
    assert_eq!(valid["result"]["valid"], true);

    let validation = run(&["validate", "\\frac{", "--json"]);
    assert_eq!(validation.status.code(), Some(1));
    let validation = stdout_json(&validation);
    assert_eq!(validation["ok"], false);
    assert_eq!(validation["result"]["valid"], false);
    assert_eq!(validation["diagnostics"][0]["code"], "parse");

    let measured = run(&["measure", "\\frac{a}{b}", "--json", "--size", "24"]);
    assert!(measured.status.success());
    let measured = stdout_json(&measured);
    assert_eq!(measured["ok"], true);
    assert_eq!(measured["result"]["units"], "em");
    assert_eq!(measured["result"]["pixels"]["units"], "px");
    assert_eq!(measured["result"]["pixels"]["px_per_em"], 24.0);

    let inspected = run(&[
        "inspect",
        "\\frac{a+b}{c}",
        "--json",
        "--section",
        "model,diagnostics",
        "--depth",
        "1",
        "--limit",
        "1",
    ]);
    assert!(inspected.status.success());
    let inspected = stdout_json(&inspected);
    assert_eq!(inspected["ok"], true);
    assert!(inspected["result"].get("document").is_none());
    assert!(inspected["result"].get("model").is_some());
    assert_eq!(inspected["result"]["pagination"]["limit"], 1);
    assert!(
        inspected["result"]["model"]["blocks"]
            .as_array()
            .unwrap()
            .len()
            <= 1
    );

    let limited = run(&["parse", "x+y+z", "--json", "--max-input-bytes", "4"]);
    assert_eq!(limited.status.code(), Some(1));
    let limited = stdout_json(&limited);
    assert_eq!(limited["ok"], false);
    assert_eq!(limited["diagnostics"][0]["code"], "resource_limit");
    assert_eq!(limited["diagnostics"][0]["details"]["actual"], 5);
}

#[test]
fn render_and_hash_report_deterministic_artifacts() {
    let directory = TestDir::new("render");
    let svg = directory.path().join("formula.svg");
    let pdf = directory.path().join("formula.pdf");
    let png = directory.path().join("formula.png");
    let rgba = directory.path().join("formula.rgba");
    let commands = directory.path().join("formula.commands.json");
    let mathml = directory.path().join("formula.mml");
    let paths = [&svg, &pdf, &png, &rgba, &commands, &mathml];
    let mut args = vec!["render", "\\frac{a}{b}", "--display", "--json", "--svg"];
    let svg_text = svg.to_str().unwrap();
    let pdf_text = pdf.to_str().unwrap();
    let png_text = png.to_str().unwrap();
    let rgba_text = rgba.to_str().unwrap();
    let commands_text = commands.to_str().unwrap();
    let mathml_text = mathml.to_str().unwrap();
    args.extend_from_slice(&[
        svg_text,
        "--pdf",
        pdf_text,
        "--png",
        png_text,
        "--rgba",
        rgba_text,
        "--commands",
        commands_text,
        "--mathml",
        mathml_text,
    ]);
    let first = run(&args);
    assert!(
        first.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    let first = stdout_json(&first);
    assert_eq!(first["ok"], true);
    let artifacts = first["artifacts"].as_array().unwrap();
    assert_eq!(artifacts.len(), 6);
    let kinds: Vec<&str> = artifacts
        .iter()
        .map(|artifact| artifact["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        ["svg", "pdf", "png", "rgba", "canvas-commands", "mathml"]
    );
    for (artifact, path) in artifacts.iter().zip(paths) {
        assert_eq!(artifact["size"], std::fs::metadata(path).unwrap().len());
        assert_eq!(artifact["sha256"].as_str().unwrap().len(), 64);
    }
    assert!(artifacts[2]["width"].as_u64().unwrap() > 0);
    assert!(artifacts[2]["height"].as_u64().unwrap() > 0);

    let second = run(&args);
    assert!(second.status.success());
    let second = stdout_json(&second);
    let left: Vec<&str> = artifacts
        .iter()
        .map(|artifact| artifact["sha256"].as_str().unwrap())
        .collect();
    let right: Vec<&str> = second["artifacts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|artifact| artifact["sha256"].as_str().unwrap())
        .collect();
    assert_eq!(left, right);

    let hashed = run(&[
        "hash",
        "\\frac{a}{b}",
        "--display",
        "--artifact",
        "svg",
        "--json",
    ]);
    assert!(hashed.status.success());
    let hashed = stdout_json(&hashed);
    assert_eq!(hashed["ok"], true);
    assert_eq!(hashed["result"]["sha256"], artifacts[0]["sha256"]);
    assert_eq!(hashed["artifacts"][0]["sha256"], artifacts[0]["sha256"]);

    let bad = run(&["render", "\\frac{", "--json"]);
    assert_eq!(bad.status.code(), Some(1));
    let bad = stdout_json(&bad);
    assert_eq!(bad["ok"], false);
    assert_eq!(bad["diagnostics"][0]["code"], "parse");
}

#[test]
fn verify_checks_files_errors_and_corpus() {
    let directory = TestDir::new("verify");
    let good = directory.path().join("good.tex");
    let bad = directory.path().join("bad.tex");
    std::fs::write(&good, "\\frac{a}{b}").unwrap();
    std::fs::write(&bad, "\\frac{").unwrap();

    let good_out = run(&["verify", "--file", good.to_str().unwrap(), "--json"]);
    assert!(good_out.status.success());
    let good_out = stdout_json(&good_out);
    assert_eq!(good_out["ok"], true);
    assert_eq!(good_out["result"]["valid"], true);
    assert_eq!(good_out["result"]["deterministic"], true);

    let bad_out = run(&[
        "verify",
        "--file",
        bad.to_str().unwrap(),
        "--expect-error",
        "--json",
    ]);
    assert!(bad_out.status.success());
    let bad_out = stdout_json(&bad_out);
    assert_eq!(bad_out["ok"], true);
    assert_eq!(bad_out["result"]["valid"], false);
    assert_eq!(bad_out["result"]["matched"], true);

    let corpus = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("tests")
        .join("corpus");
    let corpus_out = run(&["verify", "--dir", corpus.to_str().unwrap(), "--json"]);
    assert!(
        corpus_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&corpus_out.stderr)
    );
    let corpus_out = stdout_json(&corpus_out);
    assert_eq!(corpus_out["ok"], true);
    assert_eq!(corpus_out["result"]["formulas"], 223);
    assert_eq!(corpus_out["result"]["expected_errors"], 32);
    assert_eq!(corpus_out["result"]["failed"], 0);
    assert_eq!(corpus_out["result"]["deterministic"], true);
}

#[test]
fn extension_pack_flag_loads_custom_bindings_and_reports_invalid_packs() {
    let directory = TestDir::new("extension-pack");
    let pack_path = directory.path().join("custom.json");
    std::fs::write(
        &pack_path,
        r#"{
  "schema_version": "mathwright-extension-pack/1",
  "id": "cli-custom",
  "version": "1",
  "description": "CLI test pack",
  "dependencies": [],
  "symbols": [
    { "id": "cli.rel", "glyph": "≔", "role": "relation" }
  ],
  "templates": [
    {
      "id": "cli.frac",
      "description": "Fenced fraction",
      "body": { "type": "fenced_fraction", "left": "[", "right": "]", "bar": true }
    }
  ],
  "bindings": [
    {
      "format": "tex",
      "name": "clirel",
      "target": { "type": "symbol", "id": "cli.rel" }
    },
    {
      "format": "tex",
      "name": "clifrac",
      "target": { "type": "template", "id": "cli.frac" }
    }
  ]
}"#,
    )
    .unwrap();
    let pack_arg = pack_path.to_str().unwrap();

    let missing = run(&["parse", "\\clirel", "--json"]);
    assert_eq!(missing.status.code(), Some(1));

    let parsed = run(&[
        "parse",
        "\\clirel + \\clifrac{a}{b}",
        "--json",
        "--extension-pack",
        pack_arg,
    ]);
    assert!(parsed.status.success());
    let parsed_json = stdout_json(&parsed);
    assert_eq!(parsed_json["ok"], true);
    assert_eq!(parsed_json["result"]["format"], "tex");
    assert!(String::from_utf8_lossy(&parsed.stdout).contains('≔'));

    let validated = run(&[
        "validate",
        "\\clifrac{a}{b}",
        "--json",
        "--extension-pack",
        pack_arg,
    ]);
    assert!(validated.status.success());
    let validated_json = stdout_json(&validated);
    assert_eq!(validated_json["ok"], true);
    assert_eq!(validated_json["result"]["valid"], true);

    let rendered = run(&["render", "\\clirel", "--json", "--extension-pack", pack_arg]);
    assert!(rendered.status.success());
    let rendered_json = stdout_json(&rendered);
    assert_eq!(rendered_json["ok"], true);
    assert_eq!(rendered_json["result"]["format"], "tex");
    assert!(!rendered_json["artifacts"].as_array().unwrap().is_empty());

    let capabilities = run(&["capabilities", "--json"]);
    assert!(capabilities.status.success());
    let capabilities = stdout_json(&capabilities);
    assert!(
        capabilities["result"]["operations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value == "extension-pack")
    );
    assert!(
        capabilities["result"]["features"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value == "extension-packs/1")
    );

    let hashed = run(&[
        "hash",
        "\\clifrac{a}{b}",
        "--artifact",
        "canvas-commands",
        "--json",
        "--extension-pack",
        pack_arg,
    ]);
    assert!(hashed.status.success());
    assert_eq!(stdout_json(&hashed)["ok"], true);

    let malformed = directory.path().join("malformed.json");
    std::fs::write(&malformed, "{not json").unwrap();
    let invalid = run(&[
        "parse",
        "x",
        "--extension-pack",
        malformed.to_str().unwrap(),
    ]);
    assert_eq!(invalid.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&invalid.stderr).contains("invalid extension pack"),
        "stderr: {}",
        String::from_utf8_lossy(&invalid.stderr)
    );

    let conflicting = directory.path().join("conflicting.json");
    std::fs::write(
        &conflicting,
        r#"{
  "schema_version": "mathwright-extension-pack/1",
  "id": "mathtools",
  "version": "1",
  "description": "Conflicting pack",
  "dependencies": [],
  "symbols": [],
  "templates": [],
  "bindings": []
}"#,
    )
    .unwrap();
    let conflict = run(&[
        "parse",
        "x",
        "--extension-pack",
        conflicting.to_str().unwrap(),
    ]);
    assert_eq!(conflict.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&conflict.stderr);
    assert!(
        stderr.contains("extension pack failed") && stderr.contains("duplicate extension pack id"),
        "stderr: {stderr}"
    );
}
