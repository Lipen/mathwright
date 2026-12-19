//! Input verification for validity, expected errors and deterministic layout.
//!
//! Verification stays independent of render backends and agent envelopes.

use mathwright_font::MathwrightError;
use mathwright_input::{InputFormat, ParseOptions};
use mathwright_ir::{Diagnostic, DiagnosticSeverity, DiagnosticStage};
use mathwright_scene::{SceneFormat, serialize};
use serde::{Deserialize, Serialize};

use crate::engine::{Engine, LayoutOptions};

/// Result of verifying one input for validity, expectation and determinism.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyReport {
    /// Whether the input produced valid Scene output.
    pub valid: bool,
    /// Whether validity matched the caller's expectation.
    pub matched: bool,
    /// Whether repeated layout produced identical postcard bytes.
    pub deterministic: Option<bool>,
    /// Structured diagnostics collected during verification.
    pub diagnostics: Vec<Diagnostic>,
}

impl VerifyReport {
    /// Whether verification met all requested expectations.
    pub fn ok(&self) -> bool {
        self.matched && self.deterministic.unwrap_or(true)
    }
}

/// Verifies one input for validity, expected success or failure and deterministic layout.
pub fn verify_bytes(
    engine: &Engine,
    input: &[u8],
    format: InputFormat,
    display: bool,
    expect_error: bool,
) -> VerifyReport {
    let attempt = engine
        .parse_input(input, format, ParseOptions { display })
        .and_then(|parsed| {
            let first = engine.layout_ir(&parsed.document, LayoutOptions { display })?;
            first.scene.validate().map_err(MathwrightError::from)?;
            let second = engine.parse_input(input, format, ParseOptions { display })?;
            let second_output = engine.layout_ir(&second.document, LayoutOptions { display })?;
            let first_bytes =
                serialize(&first.scene, SceneFormat::Postcard).map_err(MathwrightError::from)?;
            let second_bytes = serialize(&second_output.scene, SceneFormat::Postcard)
                .map_err(MathwrightError::from)?;
            Ok((parsed, first_bytes == second_bytes))
        });
    match attempt {
        Ok((parsed, deterministic)) => {
            let matched = !expect_error;
            let mut diagnostics = parsed.diagnostics;
            if expect_error {
                diagnostics.push(verify_diagnostic(
                    "verify_unexpected_success",
                    "input was expected to fail but succeeded",
                ));
            }
            if !deterministic {
                diagnostics.push(verify_diagnostic(
                    "verify_non_deterministic",
                    "repeated layout produced different Scene bytes",
                ));
            }
            VerifyReport {
                valid: true,
                matched,
                deterministic: Some(deterministic),
                diagnostics,
            }
        }
        Err(error) => VerifyReport {
            valid: false,
            matched: expect_error,
            deterministic: None,
            diagnostics: vec![error.to_diagnostic(Some(format.as_str()))],
        },
    }
}

fn verify_diagnostic(code: &str, message: &str) -> Diagnostic {
    Diagnostic {
        code: code.to_string(),
        stage: DiagnosticStage::Layout,
        severity: DiagnosticSeverity::Error,
        message: message.to_string(),
        span: None,
        input_format: None,
        details: None,
    }
}
