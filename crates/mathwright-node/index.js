'use strict';

const path = require('node:path');

const candidates = [
  path.join(__dirname, 'mathwright_node.node'),
  path.join(__dirname, `mathwright_node.${process.platform}-${process.arch}.node`),
];

let lastError;
for (const candidate of candidates) {
  try {
    module.exports = require(candidate);
    return;
  } catch (error) {
    lastError = error;
    if (error && error.code !== 'MODULE_NOT_FOUND') {
      throw error;
    }
  }
}

throw new Error(
  `mathwright: native addon is not built. Place mathwright_node.node next to index.js or build with cargo build -p mathwright-node. ${lastError}`,
);
