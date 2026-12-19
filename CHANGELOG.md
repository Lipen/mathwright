# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog 2.0](https://keepachangelog.com/en/2.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Cargo workspace skeleton with eleven crates: core, font, scene, render, svg, raster, ffi,
  ohos, wasm, cli, fontgen, plus the `mathwright` facade crate.
- Workspace-wide dependency pins (read-fonts, skrifa, harfrust, postcard, tiny-skia, cbindgen),
  MSRV 1.88, edition 2024, and clippy lints denying `unwrap_used` / `expect_used` in libraries.
