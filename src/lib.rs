//! Mathwright — cross-platform math formula rendering engine.
//!
//! This facade crate re-exports the stable public API of the workspace:
//! [`Engine`], the Scene v1 types and the reference render backends.
//!
//! # Quickstart
//!
//! ```ignore
//! use std::sync::Arc;
//! use mathwright::{Engine, LayoutOptions};
//!
//! let mut engine = Engine::new();
//! let data: Arc<[u8]> = Arc::from(std::fs::read("fonts/latinmodern-math.otf").unwrap());
//! let id = engine.register_math_font("lm-math", data).unwrap();
//! engine.set_default_math_font(id).unwrap();
//! let output = engine.layout(r"\frac{a+b}{c}", LayoutOptions::default()).unwrap();
//! println!("width = {} em", output.scene.width);
//! ```
