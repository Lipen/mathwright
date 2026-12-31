//! Shared request-scoped options for parsing, validation, inspection, measurement and layout.

use mathwright_input::InputFormat;

use crate::inspect::InspectionFilter;
use crate::limits::Limits;

/// Common inspection filter options.
pub type InspectOptions = InspectionFilter;

/// Request-scoped opt-in line wrapping for a root display row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrapOptions {
    /// Maximum line width in hundredths of an `em`.
    pub max_width_hundredths_em: u32,
}

impl WrapOptions {
    /// Creates wrapping options from an `em` width.
    ///
    /// Returns `None` when the width is not finite, non-positive or cannot be represented in hundredths.
    pub fn from_em(width_em: f64) -> Option<Self> {
        if !width_em.is_finite() || width_em <= 0.0 {
            return None;
        }
        let hundredths = (width_em * 100.0).round();
        if !hundredths.is_finite() || hundredths < 1.0 || hundredths > f64::from(u32::MAX) {
            return None;
        }
        Some(Self {
            max_width_hundredths_em: hundredths as u32,
        })
    }

    /// Returns the maximum line width in `em`.
    pub const fn max_width_em(self) -> f64 {
        self.max_width_hundredths_em as f64 / 100.0
    }
}

/// Options applied to one engine request without changing engine state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RequestOptions {
    /// Input format; defaults to canonical TeX.
    pub format: InputFormat,
    /// Root display style.
    pub display: bool,
    /// Optional request-scoped TeX preamble source.
    pub preamble: Option<String>,
    /// Optional complete limit override for this request only.
    pub limits: Option<Limits>,
    /// Optional inspection filter.
    pub inspect: Option<InspectOptions>,
    /// Optional request-scoped root display line wrapping.
    pub wrap: Option<WrapOptions>,
}

impl RequestOptions {
    /// Creates options for TeX input in inline style.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the input format.
    pub fn with_format(mut self, format: InputFormat) -> Self {
        self.format = format;
        self
    }

    /// Sets display style.
    pub fn with_display(mut self, display: bool) -> Self {
        self.display = display;
        self
    }

    /// Sets a request-scoped TeX preamble source.
    pub fn with_preamble(mut self, preamble: impl Into<String>) -> Self {
        self.preamble = Some(preamble.into());
        self
    }

    /// Sets a complete limit override for this request.
    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.limits = Some(limits);
        self
    }

    /// Sets inspection filter options.
    pub fn with_inspect(mut self, inspect: InspectOptions) -> Self {
        self.inspect = Some(inspect);
        self
    }

    /// Sets opt-in display row wrapping.
    pub fn with_wrap(mut self, wrap: WrapOptions) -> Self {
        self.wrap = Some(wrap);
        self
    }
}
