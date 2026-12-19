'use strict';

// The generated loader picks a local build first, then the platform package
// from optionalDependencies. Keep one exports.<name> line per public symbol so
// CommonJS and named ESM imports resolve identically.
let core;
try {
  core = require('./binding.cjs');
} catch (error) {
  const platform = `${process.platform}-${process.arch}`;
  const supported =
    'linux-x64-gnu, linux-arm64-gnu, darwin-x64, darwin-arm64, win32-x64-msvc';
  const detail = error && error.message ? error.message : String(error);
  const wrapped = new Error(
    `mathwright: no native binding for ${platform}; supported platforms: ${supported}; install @mathwright/core or the matching @mathwright/core-<platform> package. ${detail}`,
  );
  wrapped.cause = error;
  throw wrapped;
}

exports.MathwrightEngine = core.MathwrightEngine;
exports.version = core.version;
exports.abiVersion = core.abiVersion;
