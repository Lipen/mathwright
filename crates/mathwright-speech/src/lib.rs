//! Neutral `speech/1` plan from canonical Math IR.
//!
//! The crate converts a [`MathIrDocument`](mathwright_ir::MathIrDocument) into
//! a deterministic, language-neutral speech tree with `NodeId` and source-span
//! links. It never depends on fonts, layout, Scene, platforms or external
//! speech-rule engines.
//!
//! The built-in [`to_english_text`] renderer is an optional basic reference and
//! fallback implementation. High-quality localized speech can use the neutral
//! plan directly or adapt it to an external engine.

#![deny(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

#[cfg(feature = "english")]
pub mod english;
mod mapping;
mod types;

pub use mapping::to_speech_document;
pub use mathwright_contract::SPEECH_SCHEMA_VERSION;
pub use types::{
    SpeechCancellationKind, SpeechDocument, SpeechError, SpeechGridKind, SpeechKind, SpeechNode,
    SpeechRole,
};

#[cfg(feature = "english")]
pub use english::to_english_text;
