//! Stateful engine facade: fonts, limits, layout and cache.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use mathwright_font::{FontData, FontSet, MathwrightError};
use mathwright_input::{
    FrontendId, InputError, InputFormat, NamedFrontend, ParseOptions, ParsedInput, Preamble,
    validate_ir_limits,
};
use mathwright_ir::MathIrDocument;
use mathwright_model::{CoverageRequest, FontMetricsReport};
use mathwright_scene::FontId;

use crate::canonical::{
    input_limits, map_input_error, parse_input_with_preamble, parse_tex_ir_with_preamble,
};
use crate::capabilities::{Capabilities, InputCapability, ValidationReport, validate_input};
use crate::inspect::{
    Inspection, Measurements, build_font_metrics_report, collect_coverage_requests,
};
use crate::layout::{LAYOUT_VERSION, LayoutOutput, layout_ir};
use crate::limits::Limits;

/// Options for a layout call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LayoutOptions {
    /// Display style (`\displaystyle` at the root).
    pub display: bool,
}

const MAX_CACHE_BYTES: usize = 2 * 1024 * 1024;

struct CacheEntry {
    source: Arc<[u8]>,
    format: InputFormat,
    display: bool,
    tick: u64,
    estimated_bytes: usize,
    output: LayoutOutput,
}

struct CacheState {
    fingerprint: u64,
    preamble_fingerprint: u64,
    layout_version: u32,
    tick: u64,
    entries: Vec<CacheEntry>,
}

impl CacheState {
    fn new(fingerprint: u64, preamble_fingerprint: u64) -> Self {
        Self {
            fingerprint,
            preamble_fingerprint,
            layout_version: LAYOUT_VERSION,
            tick: 0,
            entries: Vec::new(),
        }
    }

    fn total_bytes(&self) -> usize {
        self.entries.iter().map(|entry| entry.estimated_bytes).sum()
    }
}

/// Font registry, limits, preamble and layout cache.
pub struct Engine {
    fonts: FontSet,
    limits: Limits,
    preamble: Preamble,
    frontends: BTreeMap<FrontendId, Arc<dyn NamedFrontend>>,
    cache: Mutex<CacheState>,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

fn map_named_frontend_error(error: InputError, input: &[u8], frontend_id: &str) -> MathwrightError {
    if error.code == "resource_limit" {
        return map_input_error(error, input, None);
    }
    MathwrightError::Frontend {
        code: error.code,
        message: error.message,
        span: error.span,
        path: error.path.map(String::into_boxed_str),
        format: Some(frontend_id.to_string().into_boxed_str()),
        details: error.details.map(Box::new),
    }
}

impl Engine {
    /// Creates an engine with default limits, an empty preamble and no registered fonts.
    pub fn new() -> Self {
        let preamble = Preamble::empty();
        let preamble_fingerprint = preamble.fingerprint();
        Self {
            fonts: FontSet::new(),
            limits: Limits::default(),
            preamble,
            frontends: BTreeMap::new(),
            cache: Mutex::new(CacheState::new(0, preamble_fingerprint)),
        }
    }

    /// Compiles a bounded TeX preamble using the active resource limits.
    pub fn compile_preamble(&self, source: &str) -> Result<Preamble, MathwrightError> {
        Preamble::parse(source, &input_limits(&self.limits))
            .map_err(|error| map_input_error(error, source.as_bytes(), Some(InputFormat::Tex)))
    }

    /// Sets the active TeX preamble and clears cached layouts when it changes.
    pub fn set_preamble(&mut self, preamble: Preamble) {
        if self.preamble == preamble {
            return;
        }
        self.preamble = preamble;
        self.clear_cache();
    }

    /// Returns the active TeX preamble.
    pub fn preamble(&self) -> &Preamble {
        &self.preamble
    }

    /// Registers a statically linked custom frontend.
    pub fn register_frontend(
        &mut self,
        frontend: Arc<dyn NamedFrontend>,
    ) -> Result<FrontendId, MathwrightError> {
        let id =
            FrontendId::new(frontend.id()).map_err(|error| map_input_error(error, &[], None))?;
        if self.frontends.contains_key(&id) {
            return Err(MathwrightError::Frontend {
                code: "duplicate_frontend".to_string(),
                message: format!("frontend {id:?} is already registered"),
                span: None,
                path: None,
                format: Some(id.to_string().into_boxed_str()),
                details: None,
            });
        }
        self.frontends.insert(id.clone(), frontend);
        Ok(id)
    }

    pub(crate) fn custom_frontend_capabilities(&self) -> Vec<InputCapability> {
        self.frontends
            .values()
            .map(|frontend| InputCapability::from_named_frontend(frontend.as_ref()))
            .collect()
    }

    /// Parses bytes using a registered custom frontend.
    pub fn parse_with_frontend(
        &self,
        input: &[u8],
        frontend_id: &str,
        options: ParseOptions,
    ) -> Result<MathIrDocument, MathwrightError> {
        let Some(frontend) = self.frontends.get(frontend_id) else {
            return Err(MathwrightError::Frontend {
                code: "unknown_frontend".to_string(),
                message: format!("unknown frontend {frontend_id:?}"),
                span: None,
                path: None,
                format: Some(frontend_id.to_string().into_boxed_str()),
                details: None,
            });
        };
        let limits = input_limits(&self.limits);
        limits
            .check_input_bytes(input.len())
            .map_err(|error| map_input_error(error, input, None))?;
        let mut document = frontend
            .parse(input, &options, &limits)
            .map_err(|error| map_named_frontend_error(error, input, frontend_id))?;
        document.metadata.input_format = Some(frontend_id.to_string());
        document
            .validate()
            .map_err(|error| MathwrightError::Frontend {
                code: "ir_invalid".to_string(),
                message: error.message().to_string(),
                span: None,
                path: None,
                format: Some(frontend_id.to_string().into_boxed_str()),
                details: None,
            })?;
        validate_ir_limits(&document, &limits)
            .map_err(|error| map_input_error(error, input, None))?;
        Ok(document)
    }

    /// Lays out bytes from a registered custom frontend.
    pub fn layout_with_frontend(
        &self,
        input: &[u8],
        frontend_id: &str,
        options: LayoutOptions,
    ) -> Result<LayoutOutput, MathwrightError> {
        if self.fonts.default_math().is_none() {
            return Err(MathwrightError::font("no default math font registered"));
        }
        let document = self.parse_with_frontend(
            input,
            frontend_id,
            ParseOptions {
                display: options.display,
            },
        )?;
        let mut output = self.layout_ir(&document, options)?;
        if let Some(group) = output.scene.groups.first_mut()
            && let Ok(text) = std::str::from_utf8(input)
        {
            group.tex = Some(Arc::from(text));
        }
        output.warnings.extend(document.diagnostics.clone());
        output.diagnostics.extend(document.diagnostics);
        Ok(output)
    }

    /// Replaces resource limits and clears the layout cache.
    pub fn set_limits(&mut self, limits: Limits) {
        self.limits = limits;
        self.clear_cache();
    }

    /// Returns the active resource limits.
    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    /// Returns the machine-readable engine capabilities document.
    pub fn capabilities(&self) -> Capabilities {
        Capabilities::for_engine(self, "rust")
    }

    /// Returns a host-specific capabilities document without host outputs or deviations.
    pub fn host_capabilities(&self, host: &str) -> Capabilities {
        Capabilities::for_engine(self, host)
    }

    /// Validates input bytes without layout or rendering.
    pub fn validate_input(&self, input: &[u8], format: InputFormat) -> ValidationReport {
        validate_input(self, input, format)
    }

    /// Registers an OpenType math font.
    pub fn register_math_font(
        &mut self,
        name: &str,
        data: FontData,
    ) -> Result<FontId, MathwrightError> {
        self.check_font_limits(data.len())?;
        let id = self.fonts.register_math_font(name, data)?;
        self.sync_cache_fingerprint();
        Ok(id)
    }

    /// Registers a text font used for `\text{}` shaping.
    pub fn register_text_font(
        &mut self,
        name: &str,
        data: FontData,
    ) -> Result<FontId, MathwrightError> {
        self.check_font_limits(data.len())?;
        let id = self.fonts.register_text_font(name, data)?;
        self.sync_cache_fingerprint();
        Ok(id)
    }

    fn check_font_limits(&self, bytes: usize) -> Result<(), MathwrightError> {
        if self.fonts.len() as u64 >= self.limits.max_fonts {
            return Err(MathwrightError::ResourceLimit {
                kind: mathwright_font::LimitKind::Fonts,
                limit: self.limits.max_fonts,
                actual: self.fonts.len() as u64 + 1,
            });
        }
        if bytes as u64 > self.limits.max_font_bytes {
            return Err(MathwrightError::ResourceLimit {
                kind: mathwright_font::LimitKind::FontBytes,
                limit: self.limits.max_font_bytes,
                actual: bytes as u64,
            });
        }
        Ok(())
    }

    /// Sets the default math font.
    pub fn set_default_math_font(&mut self, id: FontId) -> Result<(), MathwrightError> {
        self.fonts.set_default_math_font(id)?;
        self.sync_cache_fingerprint();
        Ok(())
    }

    /// Sets the default text font used for `\text{}`.
    pub fn set_default_text_font(&mut self, id: FontId) -> Result<(), MathwrightError> {
        self.fonts.set_default_text_font(id)?;
        self.sync_cache_fingerprint();
        Ok(())
    }

    /// Borrows the font set for rendering or diagnostics.
    pub fn fonts(&self) -> &FontSet {
        &self.fonts
    }

    /// Drops all cached layouts.
    pub fn clear_cache(&self) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.entries.clear();
            cache.tick = 0;
        }
    }

    fn sync_cache_fingerprint(&self) {
        if let Ok(mut cache) = self.cache.lock() {
            let fingerprint = self.fonts.fingerprint();
            let preamble_fingerprint = self.preamble.fingerprint();
            if cache.fingerprint != fingerprint
                || cache.preamble_fingerprint != preamble_fingerprint
                || cache.layout_version != LAYOUT_VERSION
            {
                cache.fingerprint = fingerprint;
                cache.preamble_fingerprint = preamble_fingerprint;
                cache.layout_version = LAYOUT_VERSION;
                cache.entries.clear();
                cache.tick = 0;
            }
        }
    }

    /// Parses a TeX formula into canonical Math IR.
    pub fn parse(
        &self,
        tex: &str,
        options: LayoutOptions,
    ) -> Result<MathIrDocument, MathwrightError> {
        self.parse_with_preamble(tex, options, &self.preamble)
    }

    /// Parses a TeX formula using an explicit preamble.
    pub fn parse_with_preamble(
        &self,
        tex: &str,
        options: LayoutOptions,
        preamble: &Preamble,
    ) -> Result<MathIrDocument, MathwrightError> {
        parse_tex_ir_with_preamble(tex, &self.limits, options.display, preamble)
    }

    /// Parses a serialized canonical Math IR document from JSON.
    pub fn parse_ir_json(&self, text: &str) -> Result<MathIrDocument, MathwrightError> {
        crate::canonical::parse_ir_json(text)
    }

    /// Parses bytes in an explicit or auto-detected input format.
    pub fn parse_input(
        &self,
        input: &[u8],
        format: InputFormat,
        options: ParseOptions,
    ) -> Result<ParsedInput, MathwrightError> {
        self.parse_input_with_preamble(input, format, options, &self.preamble)
    }

    /// Parses bytes using an explicit TeX preamble.
    pub fn parse_input_with_preamble(
        &self,
        input: &[u8],
        format: InputFormat,
        options: ParseOptions,
        preamble: &Preamble,
    ) -> Result<ParsedInput, MathwrightError> {
        parse_input_with_preamble(input, format, options, &self.limits, preamble)
    }

    /// Parses a UTF-8 string in an explicit or auto-detected input format.
    pub fn parse_input_text(
        &self,
        input: &str,
        format: InputFormat,
        options: ParseOptions,
    ) -> Result<ParsedInput, MathwrightError> {
        self.parse_input(input.as_bytes(), format, options)
    }

    /// Lays out bytes from any input format and appends frontend warnings.
    pub fn layout_input(
        &self,
        input: &[u8],
        format: InputFormat,
        options: LayoutOptions,
    ) -> Result<LayoutOutput, MathwrightError> {
        self.layout_input_with_preamble(input, format, options, &self.preamble)
    }

    fn layout_input_with_preamble(
        &self,
        input: &[u8],
        format: InputFormat,
        options: LayoutOptions,
        preamble: &Preamble,
    ) -> Result<LayoutOutput, MathwrightError> {
        if input.len() as u64 > self.limits.max_input_bytes {
            return Err(MathwrightError::ResourceLimit {
                kind: mathwright_font::LimitKind::InputBytes,
                limit: self.limits.max_input_bytes,
                actual: input.len() as u64,
            });
        }
        if self.fonts.default_math().is_none() {
            return Err(MathwrightError::font("no default math font registered"));
        }
        let fingerprint = self.fonts.fingerprint();
        let preamble_fingerprint = preamble.fingerprint();
        if let Ok(mut cache) = self.cache.lock() {
            if cache.fingerprint != fingerprint
                || cache.preamble_fingerprint != preamble_fingerprint
                || cache.layout_version != LAYOUT_VERSION
            {
                cache.fingerprint = fingerprint;
                cache.preamble_fingerprint = preamble_fingerprint;
                cache.layout_version = LAYOUT_VERSION;
                cache.entries.clear();
                cache.tick = 0;
            }
            cache.tick += 1;
            let tick = cache.tick;
            if let Some(entry) = cache.entries.iter_mut().find(|entry| {
                entry.format == format
                    && entry.display == options.display
                    && entry.source.as_ref() == input
            }) {
                entry.tick = tick;
                return Ok(entry.output.clone());
            }
        }
        let parsed = parse_input_with_preamble(
            input,
            format,
            ParseOptions {
                display: options.display,
            },
            &self.limits,
            preamble,
        )?;
        let mut output = layout_ir(&parsed.document, &self.fonts, &self.limits, options.display)?;
        if let Some(group) = output.scene.groups.first_mut()
            && let Ok(text) = std::str::from_utf8(input)
        {
            group.tex = Some(Arc::from(text));
        }
        output.warnings.extend(parsed.diagnostics.clone());
        output.diagnostics.extend(parsed.diagnostics);
        let source: Arc<[u8]> = Arc::from(input);
        let estimated_bytes = output.scene.items.len() * 64 + input.len();
        if let Ok(mut cache) = self.cache.lock()
            && cache.fingerprint == fingerprint
            && cache.preamble_fingerprint == preamble_fingerprint
            && cache.layout_version == LAYOUT_VERSION
        {
            cache.tick += 1;
            let tick = cache.tick;
            let max_entries = self.limits.max_cache_entries.max(1) as usize;
            if estimated_bytes <= MAX_CACHE_BYTES {
                while cache.entries.len() >= max_entries
                    || (!cache.entries.is_empty()
                        && cache.total_bytes() + estimated_bytes > MAX_CACHE_BYTES)
                {
                    let Some((index, _)) = cache
                        .entries
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, entry)| entry.tick)
                    else {
                        break;
                    };
                    cache.entries.swap_remove(index);
                }
                cache.entries.push(CacheEntry {
                    source,
                    format,
                    display: options.display,
                    tick,
                    estimated_bytes,
                    output: output.clone(),
                });
            }
        }
        Ok(output)
    }

    /// Lays out UTF-8 input from any input format.
    pub fn layout_with_format(
        &self,
        input: &str,
        format: InputFormat,
        options: LayoutOptions,
    ) -> Result<LayoutOutput, MathwrightError> {
        self.layout_input(input.as_bytes(), format, options)
    }

    /// Inspects bytes from any input format without rendering.
    pub fn inspect_input(
        &self,
        input: &[u8],
        format: InputFormat,
        options: LayoutOptions,
    ) -> Result<Inspection, MathwrightError> {
        let parsed = self.parse_input(
            input,
            format,
            ParseOptions {
                display: options.display,
            },
        )?;
        let mut inspection = self.inspect_ir(&parsed.document, options)?;
        inspection.losses = parsed.losses;
        Ok(inspection)
    }

    /// Inspects UTF-8 input from any input format without rendering.
    pub fn inspect_with_format(
        &self,
        input: &str,
        format: InputFormat,
        options: LayoutOptions,
    ) -> Result<Inspection, MathwrightError> {
        self.inspect_input(input.as_bytes(), format, options)
    }

    /// Measures bytes from any input format without rendering.
    pub fn measure_input(
        &self,
        input: &[u8],
        format: InputFormat,
        options: LayoutOptions,
    ) -> Result<Measurements, MathwrightError> {
        let parsed = self.parse_input(
            input,
            format,
            ParseOptions {
                display: options.display,
            },
        )?;
        self.measure_ir(&parsed.document, options)
    }

    /// Measures UTF-8 input from any input format without rendering.
    pub fn measure_with_format(
        &self,
        input: &str,
        format: InputFormat,
        options: LayoutOptions,
    ) -> Result<Measurements, MathwrightError> {
        self.measure_input(input.as_bytes(), format, options)
    }

    /// Lays out a serialized canonical Math IR document from JSON.
    pub fn layout_ir_json(
        &self,
        text: &str,
        options: LayoutOptions,
    ) -> Result<LayoutOutput, MathwrightError> {
        let document = self.parse_ir_json(text)?;
        self.layout_ir(&document, options)
    }

    /// Lays out an existing canonical Math IR document.
    pub fn layout_ir(
        &self,
        document: &MathIrDocument,
        options: LayoutOptions,
    ) -> Result<LayoutOutput, MathwrightError> {
        if self.fonts.default_math().is_none() {
            return Err(MathwrightError::font("no default math font registered"));
        }
        layout_ir(document, &self.fonts, &self.limits, options.display)
    }

    /// Lays out a TeX formula and returns a Scene, model and diagnostics.
    pub fn layout(
        &self,
        tex: &str,
        options: LayoutOptions,
    ) -> Result<LayoutOutput, MathwrightError> {
        self.layout_with_preamble(tex, options, &self.preamble)
    }

    /// Lays out a TeX formula using an explicit preamble.
    pub fn layout_with_preamble(
        &self,
        tex: &str,
        options: LayoutOptions,
        preamble: &Preamble,
    ) -> Result<LayoutOutput, MathwrightError> {
        self.layout_input_with_preamble(tex.as_bytes(), InputFormat::Tex, options, preamble)
    }

    /// Inspects a TeX formula without rendering: IR, model, font metrics and diagnostics.
    pub fn inspect(
        &self,
        tex: &str,
        options: LayoutOptions,
    ) -> Result<Inspection, MathwrightError> {
        self.inspect_with_preamble(tex, options, &self.preamble)
    }

    /// Inspects a TeX formula using an explicit preamble.
    pub fn inspect_with_preamble(
        &self,
        tex: &str,
        options: LayoutOptions,
        preamble: &Preamble,
    ) -> Result<Inspection, MathwrightError> {
        let document = parse_tex_ir_with_preamble(tex, &self.limits, options.display, preamble)?;
        self.inspect_ir(&document, options)
    }

    /// Inspects an existing canonical Math IR document without rendering.
    pub fn inspect_ir(
        &self,
        document: &MathIrDocument,
        options: LayoutOptions,
    ) -> Result<Inspection, MathwrightError> {
        let output = self.layout_ir(document, options)?;
        let requests = collect_coverage_requests(document);
        let font_metrics = build_font_metrics_report(&self.fonts, &requests);
        let mut diagnostics = document.diagnostics.clone();
        diagnostics.extend(output.diagnostics);
        Ok(Inspection {
            document: document.clone(),
            model: output.model,
            font_metrics,
            diagnostics,
            losses: Vec::new(),
        })
    }

    /// Measures a TeX formula without rendering.
    pub fn measure(
        &self,
        tex: &str,
        options: LayoutOptions,
    ) -> Result<Measurements, MathwrightError> {
        self.measure_with_preamble(tex, options, &self.preamble)
    }

    /// Measures a TeX formula using an explicit preamble.
    pub fn measure_with_preamble(
        &self,
        tex: &str,
        options: LayoutOptions,
        preamble: &Preamble,
    ) -> Result<Measurements, MathwrightError> {
        let document = parse_tex_ir_with_preamble(tex, &self.limits, options.display, preamble)?;
        self.measure_ir(&document, options)
    }

    /// Measures an existing canonical Math IR document without rendering.
    pub fn measure_ir(
        &self,
        document: &MathIrDocument,
        options: LayoutOptions,
    ) -> Result<Measurements, MathwrightError> {
        let output = self.layout_ir(document, options)?;
        let root = output.model.root_block();
        let geometry = root.map(|block| block.geometry);
        Ok(Measurements {
            units: "em".to_string(),
            width: geometry.map(|g| g.width).unwrap_or(output.scene.width),
            ascent: geometry.map(|g| g.ascent).unwrap_or(output.scene.ascent),
            descent: geometry.map(|g| g.descent).unwrap_or(output.scene.descent),
            height: geometry
                .map(|g| g.height)
                .unwrap_or(output.scene.ascent + output.scene.descent),
            baseline: output.model.baseline,
            ink_bounds: geometry.and_then(|g| g.ink_bounds),
            layout_version: LAYOUT_VERSION,
            layout_fingerprint: output.model.layout_fingerprint,
        })
    }

    /// Returns public font metrics and coverage for the registered font set.
    pub fn font_metrics(&self, requests: &[CoverageRequest]) -> FontMetricsReport {
        build_font_metrics_report(&self.fonts, requests)
    }

    /// Returns the number of cached layouts (diagnostics helper).
    pub fn cache_len(&self) -> usize {
        self.cache
            .lock()
            .map(|cache| cache.entries.len())
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine_with_lm() -> Engine {
        let path: std::path::PathBuf = [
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
    fn engine_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Engine>();
    }

    #[test]
    fn cache_hits_and_invalidates_on_font_change() {
        let mut engine = engine_with_lm();
        let first = engine
            .layout(r"\frac{a}{b}", LayoutOptions::default())
            .unwrap();
        assert_eq!(engine.cache_len(), 1);
        let second = engine
            .layout(r"\frac{a}{b}", LayoutOptions::default())
            .unwrap();
        assert_eq!(first, second);
        assert_eq!(engine.cache_len(), 1);
        let _display = engine
            .layout(r"\frac{a}{b}", LayoutOptions { display: true })
            .unwrap();
        assert_eq!(engine.cache_len(), 2);
        let stix: FontData = Arc::from(
            std::fs::read(
                [
                    env!("CARGO_MANIFEST_DIR"),
                    "..",
                    "..",
                    "fonts",
                    "STIXTwoMath-Regular.otf",
                ]
                .iter()
                .collect::<std::path::PathBuf>(),
            )
            .unwrap(),
        );
        engine.register_math_font("stix-two", stix).unwrap();
        assert_eq!(engine.cache_len(), 0);
    }

    #[test]
    fn missing_default_font_is_an_error() {
        let engine = Engine::new();
        let error = engine.layout("x", LayoutOptions::default()).unwrap_err();
        assert!(error.message().contains("no default math font"));
    }
}
