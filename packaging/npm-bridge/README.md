# mathwright

Unscoped npm package for Mathwright on Node.js.

It re-exports `@mathwright/core` for CommonJS and named ESM imports without adding its own API.

## Install

```sh
npm install mathwright
```

```js
const { MathwrightEngine, version } = require("mathwright");
```

Prebuilt native addons cover Linux x64 and arm64, macOS x64 and arm64, and Windows x64.

See [Documentation](https://lipen.github.io/mathwright/docs/), [Node.js guide](https://lipen.github.io/mathwright/docs/how-to/render-on-the-web/#use-from-nodejs) and [platform adapters](https://lipen.github.io/mathwright/docs/explanation/platform-adapters/).
