//! MCP stdio protocol and shared-envelope conformance tests.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn run_protocol(messages: &[Value]) -> Vec<Value> {
    run_protocol_in_root(messages, None)
}

fn run_protocol_in_root(messages: &[Value], root: Option<&Path>) -> Vec<Value> {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mathwright-mcp"));
    if let Some(root) = root {
        command.env("MATHWRIGHT_MCP_ROOT", root);
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        for message in messages {
            writeln!(stdin, "{}", serde_json::to_string(message).unwrap()).unwrap();
        }
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn tool_call(id: u64, name: &str, arguments: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })
}

#[test]
fn mcp_initializes_lists_tools_and_returns_shared_envelopes() {
    let messages = vec![
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "test", "version": "1" }
            }
        }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
        tool_call(
            3,
            "parse",
            json!({ "input": "\\frac{a}{b}", "format": "tex" }),
        ),
        tool_call(4, "parse", json!({ "input": "\\frac{", "format": "tex" })),
        tool_call(5, "validate", json!({ "input": "\\frac{" })),
        tool_call(6, "measure", json!({ "input": "x^2", "size": 24 })),
        tool_call(
            7,
            "inspect",
            json!({ "input": "\\frac{a}{b}", "sections": ["model"], "depth": 1, "limit": 1 }),
        ),
        tool_call(
            8,
            "hash",
            json!({ "input": "\\frac{a}{b}", "artifact": "svg" }),
        ),
    ];
    let responses = run_protocol(&messages);
    assert_eq!(responses.len(), 8);
    assert_eq!(responses[0]["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(
        responses[0]["result"]["serverInfo"]["name"],
        "mathwright-mcp"
    );

    let names: Vec<&str> = responses[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "version",
            "capabilities",
            "parse",
            "validate",
            "inspect",
            "measure",
            "fragments",
            "render",
            "hash",
            "verify"
        ]
    );

    let parse = responses[2]["result"]["content"][0]["text"]
        .as_str()
        .map(|text| serde_json::from_str::<Value>(text).unwrap())
        .unwrap();
    assert_eq!(parse["schema_version"], "agent-response/1");
    assert_eq!(parse["ok"], true);
    assert_eq!(parse["result"]["document"]["schema_version"], "math-ir/1");

    let invalid = responses[3]["result"]["content"][0]["text"]
        .as_str()
        .map(|text| serde_json::from_str::<Value>(text).unwrap())
        .unwrap();
    assert_eq!(responses[3]["result"]["isError"], true);
    assert_eq!(invalid["ok"], false);
    assert_eq!(invalid["diagnostics"][0]["code"], "parse");
    assert_eq!(invalid["diagnostics"][0]["span"]["start"], 5);

    let validation = responses[4]["result"]["content"][0]["text"]
        .as_str()
        .map(|text| serde_json::from_str::<Value>(text).unwrap())
        .unwrap();
    assert_eq!(responses[4]["result"]["isError"], true);
    assert_eq!(validation["result"]["valid"], false);

    let measure = responses[5]["result"]["content"][0]["text"]
        .as_str()
        .map(|text| serde_json::from_str::<Value>(text).unwrap())
        .unwrap();
    assert_eq!(measure["result"]["units"], "em");
    assert_eq!(measure["result"]["pixels"]["units"], "px");

    let inspect = responses[6]["result"]["content"][0]["text"]
        .as_str()
        .map(|text| serde_json::from_str::<Value>(text).unwrap())
        .unwrap();
    assert!(inspect["result"].get("model").is_some());
    assert!(inspect["result"].get("document").is_none());
    assert_eq!(inspect["result"]["pagination"]["limit"], 1);
    assert_eq!(inspect["result"]["pagination"]["truncated"], true);
    assert!(inspect["result"]["pagination"]["truncated"].is_boolean());
    assert!(
        inspect["result"]["model"]["blocks"]
            .as_array()
            .unwrap()
            .len()
            <= 1
    );

    let hash = responses[7]["result"]["content"][0]["text"]
        .as_str()
        .map(|text| serde_json::from_str::<Value>(text).unwrap())
        .unwrap();
    assert_eq!(hash["ok"], true);
    assert_eq!(hash["result"]["kind"], "svg");
    assert_eq!(hash["artifacts"][0]["sha256"], hash["result"]["sha256"]);
    assert_eq!(hash["result"]["sha256"].as_str().unwrap().len(), 64);
}

#[test]
fn mcp_tools_default_to_tex_with_untrusted_profile_and_per_call_limits() {
    let messages = vec![
        json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
        tool_call(2, "parse", json!({ "input": "x^2" })),
        tool_call(
            3,
            "parse",
            json!({ "input": "\\frac{a}{b}", "format": "auto" }),
        ),
        tool_call(4, "validate", json!({ "input": "\\notacommand" })),
        tool_call(5, "validate", json!({ "input": "x+1" })),
        tool_call(
            6,
            "validate",
            json!({ "input": "abcdef", "limits": { "max_input_bytes": 4 } }),
        ),
        tool_call(
            7,
            "parse",
            json!({ "input": "x+y+z", "limits": { "max_input_bytes": 4 } }),
        ),
        tool_call(8, "parse", json!({ "input": "x+y+z" })),
        tool_call(9, "capabilities", json!({})),
        tool_call(10, "capabilities", json!({ "profile": "default" })),
        tool_call(
            11,
            "parse",
            json!({ "input": "x", "profile": "untrusted", "limits": { "max_input_bytes": 20000 } }),
        ),
        tool_call(12, "parse", json!({ "input": "x", "profile": "bogus" })),
    ];
    let responses = run_protocol(&messages);
    assert_eq!(responses.len(), 12);

    let tools = responses[0]["result"]["tools"].as_array().unwrap();
    let parse_schema = tools
        .iter()
        .find(|tool| tool["name"] == "parse")
        .unwrap()
        .pointer("/inputSchema/properties")
        .unwrap();
    assert_eq!(parse_schema["profile"]["default"], "untrusted");
    assert!(
        parse_schema["format"]["description"]
            .as_str()
            .unwrap_or_default()
            .contains("tex is the default")
    );

    let envelope = |index: usize| -> Value {
        let text = responses[index]["result"]["content"][0]["text"]
            .as_str()
            .unwrap();
        serde_json::from_str(text).unwrap()
    };

    let default_parse = envelope(1);
    assert_eq!(default_parse["ok"], true);
    assert_eq!(default_parse["result"]["format"], "tex");
    assert_eq!(default_parse["result"]["schema_version"], "parsed-input/1");

    let auto_parse = envelope(2);
    assert_eq!(auto_parse["ok"], true);
    assert_eq!(auto_parse["result"]["format"], "tex");

    let invalid = envelope(3);
    let diagnostic = &invalid["diagnostics"][0];
    assert_eq!(diagnostic["code"], "unsupported");
    assert_eq!(diagnostic["stage"], "input");
    assert!(diagnostic["span"]["start"].is_number());
    assert!(
        diagnostic["details"]["command"]
            .as_str()
            .is_some_and(|command| command.contains("notacommand"))
    );
    let repaired = envelope(4);
    assert_eq!(repaired["ok"], true);
    assert_eq!(repaired["result"]["schema_version"], "validation/1");
    assert_eq!(repaired["result"]["valid"], true);

    let limited_validation = envelope(5);
    assert_eq!(responses[5]["result"]["isError"], true);
    let diagnostic = &limited_validation["diagnostics"][0];
    assert_eq!(diagnostic["code"], "resource_limit");
    assert_eq!(diagnostic["stage"], "input");
    assert_eq!(diagnostic["details"]["limit_name"], "input_bytes");
    assert_eq!(diagnostic["details"]["limit"], 4);
    assert_eq!(diagnostic["details"]["actual"], 6);

    let limited_parse = envelope(6);
    assert_eq!(responses[6]["result"]["isError"], true);
    assert_eq!(limited_parse["diagnostics"][0]["code"], "resource_limit");
    assert_eq!(limited_parse["diagnostics"][0]["details"]["limit"], 4);
    assert_eq!(limited_parse["diagnostics"][0]["details"]["actual"], 5);
    let unoverridden = envelope(7);
    assert_eq!(unoverridden["ok"], true);

    let capabilities = envelope(8);
    assert_eq!(capabilities["result"]["limits"]["max_input_bytes"], 16384);
    let profiles: Vec<&str> = capabilities["result"]["limits_profiles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|profile| profile["name"].as_str().unwrap())
        .collect();
    assert_eq!(profiles, ["default", "untrusted"]);

    let default_profile = envelope(9);
    assert_eq!(default_profile["result"]["limits"]["max_input_bytes"], 4096);

    let exceeds_untrusted = envelope(10);
    assert_eq!(responses[10]["result"]["isError"], true);
    assert_eq!(
        exceeds_untrusted["diagnostics"][0]["code"],
        "invalid_argument"
    );
    assert_eq!(exceeds_untrusted["diagnostics"][0]["stage"], "host");

    let bogus = envelope(11);
    assert_eq!(responses[11]["result"]["isError"], true);
    assert_eq!(bogus["diagnostics"][0]["code"], "invalid_argument");
}

#[test]
fn mcp_preamble_inline_file_precedence_and_error_envelope() {
    let root = std::env::temp_dir().join(format!("mw-mcp-preamble-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("preamble.tex"), "\\newcommand{\\R}{\\mathbb{R}}").unwrap();

    let messages = vec![
        json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }),
        tool_call(
            2,
            "parse",
            json!({
                "input": "\\R",
                "format": "tex",
                "preamble": "\\newcommand{\\R}{\\mathbb{R}}"
            }),
        ),
        tool_call(
            3,
            "parse",
            json!({
                "input": "\\R",
                "format": "tex",
                "preamble": "\\newcommand{\\a}{x}\\newcommand{\\a}{y}"
            }),
        ),
        tool_call(4, "parse", json!({ "input": "x", "format": "tex" })),
        tool_call(
            5,
            "parse",
            json!({ "input": "\\R", "format": "tex", "preamble_file": "preamble.tex" }),
        ),
        tool_call(
            6,
            "parse",
            json!({
                "input": "\\Q",
                "format": "tex",
                "preamble": "\\newcommand{\\Q}{q}",
                "preamble_file": "preamble.tex"
            }),
        ),
        tool_call(
            7,
            "parse",
            json!({
                "input": "\\R",
                "format": "tex",
                "preamble": "\\newcommand{\\Q}{q}",
                "preamble_file": "preamble.tex"
            }),
        ),
        tool_call(
            8,
            "parse",
            json!({ "input": "x", "format": "tex", "preamble_file": "../outside.tex" }),
        ),
    ];
    let responses = run_protocol_in_root(&messages, Some(&root));
    std::fs::remove_dir_all(&root).ok();
    assert_eq!(responses.len(), 8);

    let tools = responses[0]["result"]["tools"].as_array().unwrap();
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        let properties = tool["inputSchema"]["properties"].as_object().unwrap();
        let has_preamble =
            properties.contains_key("preamble") && properties.contains_key("preamble_file");
        assert_eq!(
            has_preamble,
            matches!(
                name,
                "parse"
                    | "validate"
                    | "inspect"
                    | "measure"
                    | "fragments"
                    | "render"
                    | "hash"
                    | "verify"
            ),
            "preamble schema fields on tool {name}"
        );
    }

    let parse_envelope = |index: usize| -> Value {
        let text = responses[index]["result"]["content"][0]["text"]
            .as_str()
            .unwrap();
        serde_json::from_str(text).unwrap()
    };

    assert_eq!(parse_envelope(1)["ok"], true);
    let invalid = parse_envelope(2);
    assert_eq!(responses[2]["result"]["isError"], true);
    assert_eq!(invalid["ok"], false);
    assert_eq!(invalid["diagnostics"][0]["code"], "invalid_argument");
    assert_eq!(invalid["diagnostics"][0]["details"]["source"], "preamble");
    assert!(invalid["diagnostics"][0]["span"]["start"].is_number());
    assert_eq!(parse_envelope(3)["ok"], true);
    assert_eq!(parse_envelope(4)["ok"], true);
    assert_eq!(parse_envelope(5)["ok"], true);
    let inline_wins_missing = parse_envelope(6);
    assert_eq!(responses[6]["result"]["isError"], true);
    assert_eq!(inline_wins_missing["ok"], false);
    assert_eq!(responses[7]["result"]["isError"], true);
}

#[test]
fn mcp_host_errors_keep_codes_and_server_stays_alive() {
    let root = std::env::temp_dir().join(format!("mw-mcp-errors-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("broken-font.otf"), [0u8, 1, 2, 3]).unwrap();
    let messages = vec![
        tool_call(
            1,
            "parse",
            json!({ "format": "tex", "input_file": "missing.tex" }),
        ),
        tool_call(
            2,
            "inspect",
            json!({ "input": "x", "format": "tex", "font": "missing-font.otf" }),
        ),
        tool_call(
            3,
            "inspect",
            json!({ "input": "x", "format": "tex", "font": "broken-font.otf" }),
        ),
        tool_call(
            4,
            "parse",
            json!({ "input": "x", "format": "tex", "preamble_file": "../outside.tex" }),
        ),
        tool_call(5, "version", json!({})),
    ];
    let responses = run_protocol_in_root(&messages, Some(&root));
    std::fs::remove_dir_all(&root).ok();
    assert_eq!(responses.len(), 5);

    let envelope = |index: usize| -> Value {
        let text = responses[index]["result"]["content"][0]["text"]
            .as_str()
            .unwrap();
        serde_json::from_str(text).unwrap()
    };

    let missing_input = envelope(0);
    assert_eq!(responses[0]["result"]["isError"], true);
    assert_eq!(missing_input["ok"], false);
    assert_eq!(missing_input["diagnostics"][0]["code"], "io");
    assert_eq!(missing_input["diagnostics"][0]["stage"], "host");

    let missing_font = envelope(1);
    assert_eq!(responses[1]["result"]["isError"], true);
    assert_eq!(missing_font["diagnostics"][0]["code"], "io");
    assert_eq!(missing_font["diagnostics"][0]["stage"], "host");

    let broken_font = envelope(2);
    assert_eq!(responses[2]["result"]["isError"], true);
    assert_eq!(broken_font["ok"], false);
    assert_eq!(broken_font["diagnostics"][0]["code"], "font");
    assert_eq!(broken_font["diagnostics"][0]["stage"], "font");

    let outside = envelope(3);
    assert_eq!(responses[3]["result"]["isError"], true);
    assert_eq!(outside["diagnostics"][0]["code"], "invalid_argument");
    assert_eq!(outside["diagnostics"][0]["stage"], "host");

    let version = envelope(4);
    assert_eq!(responses[4]["result"]["isError"], false);
    assert_eq!(version["ok"], true);
}

#[test]
fn mcp_fragments_returns_breakable_inline_fragments() {
    let messages = vec![tool_call(
        1,
        "fragments",
        json!({ "input": "a+b=c", "format": "tex" }),
    )];
    let responses = run_protocol(&messages);
    let payload = responses[0]["result"]["content"][0]["text"]
        .as_str()
        .map(|text| serde_json::from_str::<Value>(text).unwrap())
        .unwrap();
    assert_eq!(payload["ok"], true);
    assert_eq!(payload["result"]["schema_version"], "inline-fragments/1");
    assert_eq!(payload["result"]["fragments"].as_array().unwrap().len(), 5);
    assert_eq!(payload["result"]["gaps"][2]["break_before"], "priority");
}

#[test]
fn mcp_fragments_rejects_display_wrap_options() {
    let messages = vec![tool_call(
        1,
        "fragments",
        json!({ "input": "a+b", "wrapWidth": 8.0 }),
    )];
    let responses = run_protocol(&messages);
    assert_eq!(responses[0]["result"]["isError"], true);
    let text = responses[0]["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    let payload: Value = serde_json::from_str(text).unwrap();
    assert_eq!(payload["ok"], false);
    assert_eq!(payload["diagnostics"][0]["code"], "invalid_argument");
    assert!(
        payload["diagnostics"][0]["message"]
            .as_str()
            .unwrap()
            .contains("wrap")
    );
}
