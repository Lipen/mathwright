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
    assert_eq!(version["result"]["schemas"]["omml"], "omml/1");
    assert_eq!(version["result"]["schemas"]["diagnostic"], "diagnostic/1");
    assert_eq!(
        version["result"]["schemas"]["measurements"],
        "measurements/1"
    );

    let parsed = run(&["parse", "\\frac{a}{b}", "--json"]);
    assert!(parsed.status.success());
    let parsed = stdout_json(&parsed);
    assert_eq!(parsed["ok"], true);
    assert_eq!(parsed["result"]["schema_version"], "parsed-input/1");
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
    assert_eq!(valid["result"]["schema_version"], "validation/1");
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
    assert_eq!(measured["result"]["schema_version"], "measurements/1");
    assert_eq!(measured["result"]["units"], "em");
    assert_eq!(
        measured["result"]["pixels"]["schema_version"],
        "measurements/1"
    );
    assert_eq!(measured["result"]["pixels"]["units"], "px");
    assert_eq!(measured["result"]["pixels"]["px_per_em"], 24.0);

    let inspected_all = run(&["inspect", "x", "--json"]);
    assert!(inspected_all.status.success());
    let inspected_all = stdout_json(&inspected_all);
    assert_eq!(inspected_all["result"]["schema_version"], "inspection/1");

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
    assert_eq!(inspected["result"]["pagination"]["truncated"], true);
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
    assert_eq!(
        limited["diagnostics"][0]["details"]["limit_name"],
        "input_bytes"
    );
    assert_eq!(limited["diagnostics"][0]["details"]["limit"], 4);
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
    let svg_text = std::fs::read_to_string(&svg).unwrap();
    assert!(svg_text.contains("currentColor"));
    let commands_json: Value = serde_json::from_slice(&std::fs::read(&commands).unwrap()).unwrap();
    assert_eq!(commands_json["schema_version"], "draw-commands/1");
    assert_eq!(commands_json["units"], "px");
    assert_eq!(commands_json["paint"], "theme");
    assert_eq!(commands_json["px_per_em"], 24.0);
    assert!(!commands_json["items"].as_array().unwrap().is_empty());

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
fn preamble_flag_loads_macros_and_reports_invalid_definitions() {
    let directory = TestDir::new("preamble");
    let preamble_path = directory.path().join("preamble.tex");
    std::fs::write(
        &preamble_path,
        r"\newcommand{\R}{\mathbb{R}}
\DeclareMathOperator{\Var}{Var}
\newcommand{\pair}[2]{(#1, #2)}
",
    )
    .unwrap();
    let preamble = preamble_path.to_str().unwrap();

    let missing = run(&["parse", "\\R", "--json"]);
    assert_eq!(missing.status.code(), Some(1));

    let parsed = run(&[
        "parse",
        "\\R + \\Var(X) + \\pair{a}{b}",
        "--json",
        "--preamble",
        preamble,
    ]);
    assert!(
        parsed.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&parsed.stderr)
    );
    let parsed_json = stdout_json(&parsed);
    assert_eq!(parsed_json["ok"], true);
    assert_eq!(parsed_json["result"]["format"], "tex");
    assert!(String::from_utf8_lossy(&parsed.stdout).contains("double_struck"));

    let validated = run(&["validate", "\\R", "--json", "--preamble", preamble]);
    assert!(validated.status.success());
    let validated_json = stdout_json(&validated);
    assert_eq!(validated_json["ok"], true);
    assert_eq!(validated_json["result"]["valid"], true);

    let rendered = run(&["render", "\\R", "--json", "--preamble", preamble]);
    assert!(rendered.status.success());
    let rendered_json = stdout_json(&rendered);
    assert_eq!(rendered_json["ok"], true);
    assert!(!rendered_json["artifacts"].as_array().unwrap().is_empty());

    let hashed = run(&[
        "hash",
        "\\pair{a}{b}",
        "--artifact",
        "canvas-commands",
        "--json",
        "--preamble",
        preamble,
    ]);
    assert!(hashed.status.success());
    assert_eq!(stdout_json(&hashed)["ok"], true);

    let malformed = directory.path().join("malformed.tex");
    std::fs::write(&malformed, r"\newcommand{\a}{x}\newcommand{\a}{y}").unwrap();
    let invalid = run(&[
        "parse",
        "x",
        "--json",
        "--preamble",
        malformed.to_str().unwrap(),
    ]);
    assert_eq!(invalid.status.code(), Some(1));
    let invalid = stdout_json(&invalid);
    assert_eq!(invalid["ok"], false);
    let diagnostic = &invalid["diagnostics"][0];
    assert_eq!(diagnostic["stage"], "input");
    assert_eq!(diagnostic["details"]["source"], "preamble");
    assert!(
        diagnostic["path"]
            .as_str()
            .is_some_and(|path| path.ends_with("malformed.tex"))
    );
    assert!(
        diagnostic["message"]
            .as_str()
            .is_some_and(|message| message.contains("already defined"))
    );
}

#[test]
fn host_failures_use_envelopes_and_exit_two() {
    let directory = TestDir::new("host-errors");
    let missing = directory.path().join("missing.tex");

    let missing_input = run(&["parse", "--json", "--input-file", missing.to_str().unwrap()]);
    assert_eq!(missing_input.status.code(), Some(2));
    let missing_input = stdout_json(&missing_input);
    assert_eq!(missing_input["ok"], false);
    assert_eq!(missing_input["diagnostics"][0]["code"], "io");
    assert_eq!(missing_input["diagnostics"][0]["stage"], "host");

    let bad_format = run(&["parse", "x", "--json", "--format", "bogus"]);
    assert_eq!(bad_format.status.code(), Some(2));
    let bad_format = stdout_json(&bad_format);
    assert_eq!(bad_format["ok"], false);
    assert_eq!(bad_format["diagnostics"][0]["code"], "invalid_argument");
    assert_eq!(bad_format["diagnostics"][0]["stage"], "host");

    let bad_flag = run(&["parse", "x", "--json", "--unknown-flag"]);
    assert_eq!(bad_flag.status.code(), Some(2));
    let bad_flag = stdout_json(&bad_flag);
    assert_eq!(bad_flag["ok"], false);
    assert_eq!(bad_flag["diagnostics"][0]["code"], "invalid_argument");
    assert_eq!(bad_flag["diagnostics"][0]["stage"], "host");

    let missing_preamble = run(&[
        "parse",
        "x",
        "--json",
        "--preamble",
        missing.to_str().unwrap(),
    ]);
    assert_eq!(missing_preamble.status.code(), Some(2));
    let missing_preamble = stdout_json(&missing_preamble);
    assert_eq!(missing_preamble["diagnostics"][0]["code"], "io");
    assert_eq!(missing_preamble["diagnostics"][0]["stage"], "host");
}

#[test]
fn pdf_text_flag_emits_type3_and_requires_pdf() {
    let directory = TestDir::new("pdf-text");
    let pdf = directory.path().join("formula.pdf");
    let output = run(&[
        "render",
        r"\frac{a}{b}",
        "--pdf",
        pdf.to_str().unwrap(),
        "--pdf-text",
    ]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let bytes = std::fs::read(&pdf).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Subtype /Type3"));
    assert!(!text.contains("/ActualText"));
    assert!(text.contains("/ToUnicode"));

    let missing = run(&["render", "x", "--pdf-text"]);
    assert_eq!(missing.status.code(), Some(2));
}

#[test]
fn render_color_option_resolves_svg_and_commands() {
    let directory = TestDir::new("render-color");
    let svg = directory.path().join("formula.svg");
    let commands = directory.path().join("formula.commands.json");
    let output = run(&[
        "render",
        "x",
        "--json",
        "--color",
        "#ff0000",
        "--svg",
        svg.to_str().unwrap(),
        "--commands",
        commands.to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let svg_text = std::fs::read_to_string(&svg).unwrap();
    assert!(svg_text.contains("#ff0000"));
    assert!(!svg_text.contains("currentColor"));
    let commands_json: Value = serde_json::from_slice(&std::fs::read(&commands).unwrap()).unwrap();
    assert_eq!(commands_json["paint"], "resolved");
    assert!(
        commands_json["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| { item["fill"] == "#ff0000" || item["stroke"] == "#ff0000" })
    );
}

#[test]
fn limits_profiles_apply_before_explicit_flags() {
    let capabilities = run(&["capabilities", "--profile", "untrusted", "--json"]);
    assert!(capabilities.status.success());
    let capabilities = stdout_json(&capabilities);
    assert_eq!(capabilities["result"]["limits"]["max_input_bytes"], 16384);
    let profiles: Vec<&str> = capabilities["result"]["limits_profiles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|profile| profile["name"].as_str().unwrap())
        .collect();
    assert_eq!(profiles, ["default", "untrusted"]);

    let without_profile = run(&["parse", "x", "--max-input-bytes", "5000", "--json"]);
    assert_eq!(without_profile.status.code(), Some(2));
    let without_profile = stdout_json(&without_profile);
    assert_eq!(
        without_profile["diagnostics"][0]["code"],
        "invalid_argument"
    );

    let with_untrusted = run(&[
        "parse",
        "x",
        "--profile",
        "untrusted",
        "--max-input-bytes",
        "5000",
        "--json",
    ]);
    assert!(
        with_untrusted.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&with_untrusted.stderr)
    );

    let tightened = run(&[
        "parse",
        "abcdefghij",
        "--profile",
        "untrusted",
        "--max-input-bytes",
        "5",
        "--json",
    ]);
    assert_eq!(tightened.status.code(), Some(1));
    let tightened = stdout_json(&tightened);
    let diagnostic = &tightened["diagnostics"][0];
    assert_eq!(diagnostic["code"], "resource_limit");
    assert_eq!(diagnostic["details"]["limit_name"], "input_bytes");
    assert_eq!(diagnostic["details"]["limit"], 5);
    assert_eq!(diagnostic["details"]["actual"], 10);

    let bogus = run(&["parse", "x", "--profile", "bogus", "--json"]);
    assert_eq!(bogus.status.code(), Some(2));
    let bogus = stdout_json(&bogus);
    assert_eq!(bogus["diagnostics"][0]["code"], "invalid_argument");
}

#[test]
fn validate_first_repair_loop_reports_actionable_diagnostics() {
    let invalid = run(&["validate", "\\notacommand", "--json"]);
    assert_eq!(invalid.status.code(), Some(1));
    let invalid = stdout_json(&invalid);
    assert_eq!(invalid["ok"], false);
    assert_eq!(invalid["result"]["valid"], false);
    let diagnostic = &invalid["diagnostics"][0];
    assert_eq!(diagnostic["code"], "unsupported");
    assert_eq!(diagnostic["stage"], "input");
    assert!(diagnostic["span"]["start"].is_number());
    assert!(
        diagnostic["details"]["command"]
            .as_str()
            .is_some_and(|command| command.contains("notacommand"))
    );

    let repaired = run(&["validate", "x+1", "--json"]);
    assert!(repaired.status.success());
    let repaired = stdout_json(&repaired);
    assert_eq!(repaired["ok"], true);
    assert_eq!(repaired["result"]["valid"], true);

    let limited = run(&["validate", "abcdef", "--max-input-bytes", "4", "--json"]);
    assert_eq!(limited.status.code(), Some(1));
    let limited = stdout_json(&limited);
    let diagnostic = &limited["diagnostics"][0];
    assert_eq!(diagnostic["code"], "resource_limit");
    assert_eq!(diagnostic["stage"], "input");
    assert_eq!(diagnostic["details"]["limit_name"], "input_bytes");
    assert_eq!(diagnostic["details"]["limit"], 4);
    assert_eq!(diagnostic["details"]["actual"], 6);
}

#[test]
fn inspect_model_serializes_scene_bindings() {
    let output = run(&["inspect", r"\frac{a+b}{c}", "--section", "model", "--json"]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let json = stdout_json(&output);
    let model = &json["result"]["model"];
    let bindings = model["scene_bindings"].as_array().unwrap();
    assert!(!bindings.is_empty());
    assert!(bindings.iter().all(|binding| {
        binding["origin"].as_str().is_some()
            && binding["block_id"].as_u64().is_some()
            && binding["item_range"]["start"].as_u64().is_some()
            && binding["item_range"]["end"].as_u64().is_some()
    }));
    let groups = model["scene_group_bindings"].as_array().unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["group_index"], 0);
}
