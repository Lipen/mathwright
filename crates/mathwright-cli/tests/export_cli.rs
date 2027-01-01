//! Text export CLI contract tests.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::process::{Command, Output};

use serde_json::Value;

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
fn export_command_returns_plain_and_json_text() {
    let plain = run(&["export", "\\frac{a+b}{c}", "--to", "tex"]);
    assert!(
        plain.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&plain.stderr)
    );
    let plain_text = String::from_utf8(plain.stdout).unwrap();
    assert_eq!(plain_text.trim(), "\\frac{a + b}{c}");

    let json = run(&[
        "export",
        "\\frac{a+b}{c}",
        "--from",
        "tex",
        "--to",
        "tex",
        "--json",
    ]);
    assert!(json.status.success());
    let json = stdout_json(&json);
    assert_eq!(json["schema_version"], "agent-response/1");
    assert_eq!(json["ok"], true);
    assert_eq!(json["result"]["format"], "tex");
    assert_eq!(json["result"]["text"], "\\frac{a + b}{c}");
    assert_eq!(json["result"]["losses"].as_array().unwrap().len(), 0);

    let unicode = run(&["export", "(x+y)", "--to", "unicodemath", "--json"]);
    assert!(unicode.status.success());
    let unicode = stdout_json(&unicode);
    assert_eq!(unicode["ok"], true);
    assert_eq!(unicode["result"]["format"], "unicodemath");
    assert_eq!(unicode["result"]["text"], "(x + y)");
    assert_eq!(
        unicode["result"]["losses"][0]["code"],
        "operator_parens_fenced"
    );

    let capabilities = run(&["capabilities", "--json"]);
    assert!(capabilities.status.success());
    let capabilities = stdout_json(&capabilities);
    let outputs = capabilities["result"]["outputs"].as_array().unwrap();
    assert!(outputs.contains(&Value::from("tex")));
    assert!(outputs.contains(&Value::from("unicodemath")));
    assert!(outputs.contains(&Value::from("omml")));
    assert!(outputs.contains(&Value::from("speech")));

    let omml = run(&[
        "export",
        "\\frac{a+b}{c}",
        "--from",
        "tex",
        "--to",
        "omml",
        "--display",
        "--json",
    ]);
    assert!(
        omml.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&omml.stderr)
    );
    let omml = stdout_json(&omml);
    assert_eq!(omml["ok"], true);
    assert_eq!(omml["result"]["format"], "omml");
    let text = omml["result"]["text"].as_str().unwrap();
    assert!(text.starts_with("<m:oMathPara "), "{text}");
    assert!(text.ends_with("</m:oMath></m:oMathPara>"), "{text}");
    assert!(!text.contains('\n'), "{text}");
    assert_eq!(omml["result"]["losses"].as_array().unwrap().len(), 0);
}

#[test]
fn speech_command_returns_text_and_plan() {
    let plain = run(&["speech", "\\frac{a+b}{c}"]);
    assert!(
        plain.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&plain.stderr)
    );
    assert_eq!(
        String::from_utf8(plain.stdout).unwrap().trim(),
        "the fraction with numerator a plus b and denominator c"
    );

    let json = run(&["speech", "\\frac{a+b}{c}", "--json"]);
    assert!(json.status.success());
    let json = stdout_json(&json);
    assert_eq!(json["schema_version"], "agent-response/1");
    assert_eq!(json["ok"], true);
    assert_eq!(
        json["result"]["text"],
        "the fraction with numerator a plus b and denominator c"
    );
    assert_eq!(json["result"]["document"]["schema_version"], "speech/1");
    assert_eq!(
        json["result"]["document"]["root"]["children"][0]["kind"]["type"],
        "fraction"
    );

    let mathml = run(&[
        "speech",
        "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>",
        "--format",
        "mathml",
        "--json",
    ]);
    assert!(mathml.status.success());
    let mathml = stdout_json(&mathml);
    assert_eq!(
        mathml["result"]["document"]["root"]["children"][0]["kind"]["type"],
        "fraction"
    );
}

#[test]
fn export_command_reports_structured_failures() {
    let invalid_target = run(&["export", "x", "--to", "typst", "--json"]);
    assert_eq!(invalid_target.status.code(), Some(2));
    let invalid_target = stdout_json(&invalid_target);
    assert_eq!(invalid_target["ok"], false);
    assert_eq!(invalid_target["diagnostics"][0]["code"], "invalid_argument");
    assert_eq!(invalid_target["diagnostics"][0]["stage"], "host");

    let parse_error = run(&["export", "\\frac{", "--json"]);
    assert_eq!(parse_error.status.code(), Some(1));
    let parse_error = stdout_json(&parse_error);
    assert_eq!(parse_error["ok"], false);
    assert_eq!(parse_error["diagnostics"][0]["code"], "parse");
    assert_eq!(parse_error["diagnostics"][0]["span"]["start"], 5);
}

#[test]
fn fragments_command_returns_breakable_inline_fragments() {
    let plain = run(&["fragments", "a+b=c"]);
    assert!(plain.status.success());
    let plain = stdout_json(&plain);
    assert_eq!(plain["schema_version"], "inline-fragments/1");
    assert_eq!(plain["fragments"].as_array().unwrap().len(), 5);
    assert_eq!(plain["gaps"][0]["break_before"], "good");
    assert_eq!(plain["gaps"][2]["break_before"], "priority");

    let json = run(&["fragments", "a+b=c", "--json"]);
    assert!(json.status.success());
    let json = stdout_json(&json);
    assert_eq!(json["schema_version"], "agent-response/1");
    assert_eq!(json["ok"], true);
    assert_eq!(json["result"]["schema_version"], "inline-fragments/1");
}
