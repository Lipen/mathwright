'use strict';

// The bridge has no implementation of its own: keep one exports.<name> line
// per @mathwright/core symbol so CommonJS and named ESM imports resolve alike.
const core = require('@mathwright/core');

exports.MathwrightEngine = core.MathwrightEngine;
exports.version = core.version;
exports.abiVersion = core.abiVersion;
exports.parseMathwrightError = core.parseMathwrightError;
