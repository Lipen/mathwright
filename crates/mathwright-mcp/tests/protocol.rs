//! MCP stdio protocol and shared-envelope conformance tests.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn run_protocol(messages: &[Value]) -> Vec<Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mathwright-mcp"))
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
