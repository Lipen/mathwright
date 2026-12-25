//! Static custom frontend plugin contract tests.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::sync::Arc;

use mathwright_core::{
    Engine, FrontendId, InputFormat, LayoutOptions, LimitKind, Limits, MathwrightError,
    NamedFrontend, NamedFrontendCapabilities, ParseOptions, to_math_ml_document,
};
use mathwright_font::FontData;
use mathwright_input::{InputError, InputLimits};
use mathwright_ir::{MathIrDocument, SourceSpan};

struct BracketFrontend;

impl NamedFrontend for BracketFrontend {
    fn id(&self) -> &str {
        "bracket-tex"
    }

    fn capabilities(&self) -> NamedFrontendCapabilities {
        NamedFrontendCapabilities {
            profile: "bracketed TeX test subset",
            versions: &["bracket-tex/1"],
            supported: &["bracketed TeX"],
            unsupported: &["nesting"],
            unknown_attribute_policy: "reject",
            loss_codes: &[],
        }
    }

    fn parse(
        &self,
        input: &[u8],
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<MathIrDocument, InputError> {
        limits.check_input_bytes(input.len())?;
        let text = std::str::from_utf8(input).map_err(|error| {
            InputError::new(
                "invalid_utf8",
                format!("input is not valid UTF-8 at byte {}", error.valid_up_to()),
            )
            .with_span(SourceSpan {
                start: error.valid_up_to(),
                end: error.valid_up_to(),
            })
        })?;
        let Some(inner) = text
            .strip_prefix('[')
            .and_then(|value| value.strip_suffix(']'))
        else {
            return Err(
                InputError::new("parse", "bracket-tex input must be wrapped in [ ]").with_span(
                    SourceSpan {
                        start: 0,
                        end: text.len(),
                    },
                ),
            );
        };
        let parsed = mathwright_input::parse_with_format(
            inner.as_bytes(),
            InputFormat::Tex,
            options,
            limits,
        )?;
        Ok(parsed.document)
    }
}

fn engine_with_lm() -> Engine {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "..",
        "..",
        "fonts",
        "latinmodern-math.otf",
    ]
    .iter()
    .collect();
    let data: FontData = Arc::from(std::fs::read(path).unwrap());
    let mut engine = Engine::new();
    let id = engine.register_math_font("lm-math", data).unwrap();
    engine.set_default_math_font(id).unwrap();
    engine
}

#[test]
fn registered_frontend_parses_layouts_and_reports_capabilities() {
    let mut engine = engine_with_lm();
    let id = engine.register_frontend(Arc::new(BracketFrontend)).unwrap();
    assert_eq!(id.as_str(), "bracket-tex");
    assert!(FrontendId::new("bracket-tex").is_ok());

    let document = engine
        .parse_with_frontend(b"[x^2 + 1]", "bracket-tex", ParseOptions::default())
        .unwrap();
    assert_eq!(
        document.metadata.input_format.as_deref(),
        Some("bracket-tex")
    );
    assert!(to_math_ml_document(&document).contains("<msup>"));

    let output = engine
        .layout_with_frontend(b"[\\frac{a}{b}]", "bracket-tex", LayoutOptions::default())
        .unwrap();
    assert!(output.scene.width > 0.0);
    assert_eq!(
        output.scene.groups[0].tex.as_deref(),
        Some("[\\frac{a}{b}]")
    );

    let capabilities = engine.capabilities();
    let custom = capabilities
        .inputs
        .iter()
        .find(|input| input.format == "bracket-tex")
        .unwrap();
    assert_eq!(custom.versions, ["bracket-tex/1"]);
    assert_eq!(custom.supported, ["bracketed TeX"]);
    assert_eq!(custom.unknown_attribute_policy, "reject");
    assert!(capabilities.to_json().unwrap().contains("bracket-tex"));
}

#[test]
fn frontend_errors_and_limits_keep_named_format() {
    let mut engine = engine_with_lm();
    engine.register_frontend(Arc::new(BracketFrontend)).unwrap();

    let error = engine
        .parse_with_frontend(b"x+1", "bracket-tex", ParseOptions::default())
        .unwrap_err();
    match error {
        MathwrightError::Frontend {
            code, span, format, ..
        } => {
            assert_eq!(code, "parse");
            assert_eq!(span.map(|span| span.start), Some(0));
            assert_eq!(format.as_deref(), Some("bracket-tex"));
        }
        other => panic!("unexpected error: {other:?}"),
    }

    let unknown = engine
        .parse_with_frontend(b"[x]", "missing-frontend", ParseOptions::default())
        .unwrap_err();
    assert!(matches!(
        unknown,
        MathwrightError::Frontend { ref code, ref format, .. }
            if code == "unknown_frontend" && format.as_deref() == Some("missing-frontend")
    ));

    engine.set_limits(Limits {
        max_input_bytes: 2,
        ..Limits::default()
    });
    let limited = engine
        .parse_with_frontend(b"[x]", "bracket-tex", ParseOptions::default())
        .unwrap_err();
    assert!(matches!(
        limited,
        MathwrightError::ResourceLimit { kind, limit, actual }
            if kind == LimitKind::InputBytes && limit == 2 && actual == 3
    ));
}

#[test]
fn frontend_registration_rejects_reserved_invalid_and_duplicate_ids() {
    struct NamedFrontendStub(&'static str);
    impl NamedFrontend for NamedFrontendStub {
        fn id(&self) -> &str {
            self.0
        }
        fn parse(
            &self,
            _input: &[u8],
            _options: &ParseOptions,
            _limits: &InputLimits,
        ) -> Result<MathIrDocument, InputError> {
            Err(InputError::new("parse", "unused"))
        }
    }

    let mut engine = Engine::new();
    for id in ["tex", "auto", "mathml", "Bad", "", "has space"] {
        let error = engine
            .register_frontend(Arc::new(NamedFrontendStub(id)))
            .unwrap_err();
        assert!(
            matches!(error, MathwrightError::Frontend { .. }),
            "id = {id:?}"
        );
    }
    engine
        .register_frontend(Arc::new(NamedFrontendStub("custom.front-end")))
        .unwrap();
    let duplicate = engine
        .register_frontend(Arc::new(NamedFrontendStub("custom.front-end")))
        .unwrap_err();
    assert!(matches!(
        duplicate,
        MathwrightError::Frontend { ref code, .. } if code == "duplicate_frontend"
    ));
}
