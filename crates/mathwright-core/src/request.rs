//! Shared request-scoped options for parsing, validation, inspection, measurement and layout.

use mathwright_input::InputFormat;

use crate::inspect::InspectionFilter;
use crate::limits::Limits;

/// Common inspection filter options.
pub type InspectOptions = InspectionFilter;

/// Horizontal alignment of lines produced by opt-in display wrapping.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WrapAlign {
    /// Center every visual line inside the width of the widest line.
    #[default]
    Center,
    /// Place every visual line at the left edge.
    Left,
}

impl WrapAlign {
    /// Returns the stable lowercase option name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Center => "center",
            Self::Left => "left",
        }
    }

    /// Parses `"left"` or `"center"`.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "center" | "centre" => Some(Self::Center),
            "left" => Some(Self::Left),
            _ => None,
        }
    }
}

/// Request-scoped opt-in line wrapping for a root display row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WrapOptions {
    /// Maximum line width in hundredths of an `em`.
    pub max_width_hundredths_em: u32,
    /// Alignment of all visual lines.
    pub align: WrapAlign,
}

impl WrapOptions {
    /// Creates wrapping options from an `em` width with centered lines.
    ///
    /// Returns `None` when the width is not finite, non-positive or cannot be represented in hundredths.
    pub fn from_em(width_em: f64) -> Option<Self> {
        Self::from_em_with_align(width_em, WrapAlign::default())
    }

    /// Creates wrapping options from an `em` width and an explicit alignment.
    ///
    /// Returns `None` when the width is not finite, non-positive or cannot be represented in hundredths.
    pub fn from_em_with_align(width_em: f64, align: WrapAlign) -> Option<Self> {
        if !width_em.is_finite() || width_em <= 0.0 {
            return None;
        }
        let hundredths = (width_em * 100.0).round();
        if !hundredths.is_finite() || hundredths < 1.0 || hundredths > f64::from(u32::MAX) {
            return None;
        }
        Some(Self {
            max_width_hundredths_em: hundredths as u32,
            align,
        })
    }

    /// Returns a copy with a different line alignment.
    pub const fn with_align(mut self, align: WrapAlign) -> Self {
        self.align = align;
        self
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
}

/// Request options for operations that lay out math, adding opt-in display wrapping.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LayoutRequestOptions {
    /// Parsing, preamble, limits and display options shared with request operations.
    pub request: RequestOptions,
    /// Optional request-scoped root display line wrapping.
    pub wrap: Option<WrapOptions>,
}

impl LayoutRequestOptions {
    /// Creates default TeX inline layout request options without wrapping.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates layout request options from common request options without wrapping.
    pub fn from_request(request: RequestOptions) -> Self {
        Self {
            request,
            wrap: None,
        }
    }

    /// Sets the input format.
    pub fn with_format(mut self, format: InputFormat) -> Self {
        self.request.format = format;
        self
    }

    /// Sets display style.
    pub fn with_display(mut self, display: bool) -> Self {
        self.request.display = display;
        self
    }

    /// Sets a request-scoped TeX preamble source.
    pub fn with_preamble(mut self, preamble: impl Into<String>) -> Self {
        self.request.preamble = Some(preamble.into());
        self
    }

    /// Sets a complete limit override for this request.
    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.request.limits = Some(limits);
        self
    }

    /// Sets inspection filter options.
    pub fn with_inspect(mut self, inspect: InspectOptions) -> Self {
        self.request.inspect = Some(inspect);
        self
    }

    /// Sets opt-in display row wrapping.
    pub fn with_wrap(mut self, wrap: WrapOptions) -> Self {
        self.wrap = Some(wrap);
        self
    }
}

impl From<RequestOptions> for LayoutRequestOptions {
    fn from(request: RequestOptions) -> Self {
        Self::from_request(request)
    }
}
