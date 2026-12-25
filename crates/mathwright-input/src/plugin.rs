//! Static frontend plugin contract.
//!
//! A custom frontend is linked at compile time, registered on an engine by its string
//! identifier, and returns canonical Math IR. The host compile step chooses which plugins
//! are available; there is no runtime loading or dynamic ABI.

use std::borrow::Borrow;
use std::fmt;

use mathwright_ir::MathIrDocument;

use crate::contract::{InputFormat, ParseOptions};
use crate::error::InputError;
use crate::limits::InputLimits;

/// Stable identifier for a statically registered custom frontend.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FrontendId(String);

impl FrontendId {
    /// Validates and creates a custom frontend identifier.
    pub fn new(id: impl Into<String>) -> Result<Self, InputError> {
        let id = id.into();
        if id.is_empty() || id.len() > 64 {
            return Err(InputError::new(
                "invalid_argument",
                "frontend id must contain 1 to 64 characters",
            ));
        }
        let mut chars = id.chars();
        let Some(first) = chars.next() else {
            return Err(InputError::new(
                "invalid_argument",
                "frontend id must not be empty",
            ));
        };
        if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
            return Err(InputError::new(
                "invalid_argument",
                "frontend id must start with a lowercase ASCII letter or digit",
            ));
        }
        if !chars.all(|ch| {
            ch.is_ascii_lowercase() || ch.is_ascii_digit() || matches!(ch, '-' | '_' | '.')
        }) {
            return Err(InputError::new(
                "invalid_argument",
                "frontend id may contain lowercase ASCII letters, digits, '-', '_' and '.'",
            ));
        }
        if InputFormat::parse(&id).is_some() {
            return Err(InputError::new(
                "invalid_argument",
                format!("frontend id {id:?} is reserved by a built-in format"),
            ));
        }
        Ok(Self(id))
    }

    /// Returns the stable identifier string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Borrow<str> for FrontendId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for FrontendId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for FrontendId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Capability metadata declared by a custom frontend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedFrontendCapabilities {
    /// Named subset or profile description.
    pub profile: &'static str,
    /// Accepted syntax or schema versions.
    pub versions: &'static [&'static str],
    /// Supported constructs.
    pub supported: &'static [&'static str],
    /// Known unsupported constructs.
    pub unsupported: &'static [&'static str],
    /// Policy for unknown attributes or elements.
    pub unknown_attribute_policy: &'static str,
    /// Stable loss code vocabulary.
    pub loss_codes: &'static [&'static str],
}

impl Default for NamedFrontendCapabilities {
    fn default() -> Self {
        Self {
            profile: "custom",
            versions: &[],
            supported: &[],
            unsupported: &[],
            unknown_attribute_policy: "reject",
            loss_codes: &[],
        }
    }
}

/// Statically linked custom input frontend.
///
/// Implementations must be deterministic, respect `limits`, and return valid canonical
/// Math IR. The engine validates the returned document and enforces input limits.
pub trait NamedFrontend: Send + Sync {
    /// Returns the stable identifier used by `Engine::parse_with_frontend`.
    fn id(&self) -> &str;

    /// Returns the declared capability metadata.
    fn capabilities(&self) -> NamedFrontendCapabilities {
        NamedFrontendCapabilities::default()
    }

    /// Parses bytes into canonical Math IR.
    fn parse(
        &self,
        input: &[u8],
        options: &ParseOptions,
        limits: &InputLimits,
    ) -> Result<MathIrDocument, InputError>;
}
