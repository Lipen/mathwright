# mathwright

Unscoped bridge for the Mathwright Node.js packages.
It re-exports `@mathwright/core` without adding its own API.

## Install

```sh
npm install mathwright
```

```js
const { MathwrightEngine, version } = require('mathwright');
```

Named ESM imports work the same way.

See [platform adapters](https://lipen.github.io/mathwright/docs/explanation/platform-adapters/) for the full adapter matrix.
