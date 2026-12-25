//! Shared request-scoped options for parsing, validation, inspection, measurement and layout.

use mathwright_input::InputFormat;

use crate::inspect::InspectionFilter;
use crate::limits::Limits;

/// Common inspection filter options.
pub type InspectOptions = InspectionFilter;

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
