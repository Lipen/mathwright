//! Stateful engine facade: fonts, limits, layout and cache.

use std::sync::{Arc, Mutex};

use mathwright_font::{FontData, FontSet, MathwrightError};
use mathwright_scene::FontId;

use crate::layout::{LAYOUT_VERSION, LayoutOutput, layout_expr};
use crate::limits::Limits;
use crate::parser::parse_with_display;

/// Options for a layout call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LayoutOptions {
    /// Display style (`\displaystyle` at the root).
    pub display: bool,
}

const MAX_CACHE_BYTES: usize = 2 * 1024 * 1024;

struct CacheEntry {
    tex: Arc<str>,
    display: bool,
    tick: u64,
    estimated_bytes: usize,
    output: LayoutOutput,
}

struct CacheState {
    fingerprint: u64,
    layout_version: u32,
    tick: u64,
    entries: Vec<CacheEntry>,
}

impl CacheState {
    fn new(fingerprint: u64) -> Self {
        Self {
            fingerprint,
            layout_version: LAYOUT_VERSION,
            tick: 0,
            entries: Vec::new(),
        }
    }

    fn total_bytes(&self) -> usize {
        self.entries.iter().map(|entry| entry.estimated_bytes).sum()
    }
}

/// Font registry, limits and layout cache.
pub struct Engine {
    fonts: FontSet,
    limits: Limits,
    cache: Mutex<CacheState>,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    /// Creates an engine with default limits and no registered fonts.
    pub fn new() -> Self {
        Self {
            fonts: FontSet::new(),
            limits: Limits::default(),
            cache: Mutex::new(CacheState::new(0)),
        }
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

    /// Registers an OpenType math font.
    pub fn register_math_font(
        &mut self,
        name: &str,
        data: FontData,
    ) -> Result<FontId, MathwrightError> {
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
        let id = self.fonts.register_text_font(name, data)?;
        self.sync_cache_fingerprint();
        Ok(id)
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
            if cache.fingerprint != fingerprint || cache.layout_version != LAYOUT_VERSION {
                cache.fingerprint = fingerprint;
                cache.layout_version = LAYOUT_VERSION;
                cache.entries.clear();
                cache.tick = 0;
            }
        }
    }

    /// Parses and lays out a TeX formula, returning a Scene and diagnostics.
    pub fn layout(
        &self,
        tex: &str,
        options: LayoutOptions,
    ) -> Result<LayoutOutput, MathwrightError> {
        if tex.len() as u64 > self.limits.max_input_bytes {
            return Err(MathwrightError::ResourceLimit {
                kind: mathwright_font::LimitKind::InputBytes,
                limit: self.limits.max_input_bytes,
            });
        }
        if self.fonts.default_math().is_none() {
            return Err(MathwrightError::font("no default math font registered"));
        }
        let fingerprint = self.fonts.fingerprint();
        if let Ok(mut cache) = self.cache.lock() {
            if cache.fingerprint != fingerprint || cache.layout_version != LAYOUT_VERSION {
                cache.fingerprint = fingerprint;
                cache.layout_version = LAYOUT_VERSION;
                cache.entries.clear();
                cache.tick = 0;
            }
            cache.tick += 1;
            let tick = cache.tick;
            if let Some(entry) = cache
                .entries
                .iter_mut()
                .find(|entry| entry.display == options.display && &*entry.tex == tex)
            {
                entry.tick = tick;
                return Ok(entry.output.clone());
            }
        }
        let expr = parse_with_display(tex, &self.limits, options.display)?;
        let mut output = layout_expr(&expr, &self.fonts, &self.limits, options.display)?;
        let tex_arc: Arc<str> = Arc::from(tex);
        if let Some(group) = output.scene.groups.first_mut() {
            group.tex = Some(tex_arc.clone());
        }
        let estimated_bytes = output.scene.items.len() * 64 + tex.len();
        if let Ok(mut cache) = self.cache.lock()
            && cache.fingerprint == fingerprint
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
                    tex: tex_arc,
                    display: options.display,
                    tick,
                    estimated_bytes,
                    output: output.clone(),
                });
            }
        }
        Ok(output)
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
