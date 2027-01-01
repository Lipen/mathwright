---
title: "JSON schemas"
description: "The schemas in this directory describe every public JSON contract emitted by Mathwright."
---

The schemas in this directory describe every public JSON contract emitted by Mathwright.

| Schema | Version | Contract |
|---|---|---|
| [`agent-response-1.json`](/mathwright/docs/reference/schemas/agent-response-1.json) | `agent-response/1` | Common CLI and MCP response envelope |
| [`ast-json-1.json`](/mathwright/docs/reference/schemas/ast-json-1.json) | `ast-json/1` | Strict programmatic Math IR input envelope |
| [`math-ir-1.json`](/mathwright/docs/reference/schemas/math-ir-1.json) | `math-ir/1` | Canonical Math IR document with presentation hints |
| [`math-model-1.json`](/mathwright/docs/reference/schemas/math-model-1.json) | `math-model/1` | Public virtual model, block geometry and Scene bindings |
| [`diagnostic-1.json`](/mathwright/docs/reference/schemas/diagnostic-1.json) | `diagnostic/1` | Diagnostic for errors, warnings and losses with structured details |
| [`capabilities-1.json`](/mathwright/docs/reference/schemas/capabilities-1.json) | `capabilities/1` | Host capabilities, limits, profiles and schema versions |
| [`measurements-1.json`](/mathwright/docs/reference/schemas/measurements-1.json) | `measurements/1` | Inline `em` and pixel measurements with baseline and ink bounds |
| [`fonts-1.json`](/mathwright/docs/reference/schemas/fonts-1.json) | `fonts/1` | Font introspection report with roles, metrics, coverage and text fallback chain |
| [`draw-commands-1.json`](/mathwright/docs/reference/schemas/draw-commands-1.json) | `draw-commands/1` | Vector draw commands with units, paint mode and precision |
| [`speech-1.json`](/mathwright/docs/reference/schemas/speech-1.json) | `speech/1` | Neutral speech plan from Math IR with semantic roles, source links and normalized constructs |
| [`inline-fragments-1.json`](/mathwright/docs/reference/schemas/inline-fragments-1.json) | `inline-fragments/1` | Breakable inline formula fragments with metrics, path data, gaps and break priorities |

Schema versions are independent of the package version.
The `/N` suffix covers the shape and meaning of the fields.
Optional fields may be added within `/N`, while removing, renaming or changing the type or meaning of a field requires `/N+1`.
Input schemas reject unknown fields unless the schema allows extension through `extensions`.
Output decoders in hosts ignore unknown optional fields when their strict test decoders allow it.
String enums in public schemas are closed within `/1`, and a new value requires `/N+1`.
Extension data belongs in `details` or `extensions`.
Wire fields use snake_case, and top-level response schemas carry `schema_version`.
The internal Scene format and `LAYOUT_VERSION` stay internal and do not appear in the public capabilities document.
