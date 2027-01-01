---
title: "Breakable inline formula fragments"
description: "Hand a long inline formula to a host paragraph engine as self-contained breakable fragments, gaps and break priorities."
---

A host paragraph engine owns line breaking, alignment and justification.
Mathwright does not choose paragraph lines, but it can split a long inline formula into self-contained fragments that the host can flow across lines.
Use `inlineFragments` when an inline formula is too long for one line and the host controls paragraph layout.

Only the root `Row` is split.
Fractions, radicals, scripts, delimiters, environments, accents and text runs stay atomic, so a single fragment may still be wider than the host line.
Transparent root style wrappers such as `\mathbf{...}` and `\color{...}{...}` are unwrapped when the wrapper is the only root atom, so the root row still splits.
A styled group that sits among several root atoms stays atomic, because only the root `Row` is split.
The host decides how to handle that overflow.
Fragment `width` is a signed advance width: explicit negative spacing such as `\!` produces a fragment with a negative width, while the total formula `width` is clamped at zero like ordinary layout.

## Result shape

`inlineFragments` returns the `inline-fragments/1` document:

| Field | Meaning |
|---|---|
| `width`, `ascent`, `descent` | Total formula metrics in root `em` when fragments are placed sequentially |
| `fragments` | Ordered self-contained fragments with local `width`, `ascent`, `descent`, `baseline`, optional source `span` and `paths` |
| `gaps` | Gaps between adjacent fragments with `after`, `width` and `break_before` |
| `warnings` | Non-fatal diagnostics from parsing or layout |

JavaScript hosts return fragment source `span` offsets in UTF-16 code units and the matching UTF-8 `byte_span`; C ABI and native JSON results carry UTF-8 byte offsets in `span`.
Each fragment path has the `draw-commands/1` item shape: `d`, `fill`, `stroke` and `stroke_width`.
Paths use root `em` units with y pointing down from the fragment top-left, so the baseline sits at `baseline` equal to `ascent`.
`fill` and `stroke` use explicit CSS hex colors when a Scene item has a color, and `currentColor` for theme paint.
The host scales paths by its own `pxPerEm` and places each fragment top-left at `baselineY - fragment.ascent * pxPerEm`.

`break_before` is one of `forbidden`, `allowed`, `good` or `priority`.
A break before a top-level relation has `priority`, a break before a top-level binary operator has `good`, and a break after a non-negative explicit `Space` has `allowed`.
Every other gap is `forbidden`.
This intentionally differs from TeX's after-relation penalty and keeps operators at the start of wrapped lines.
TeΧ authors can control the next break point explicitly with `\nobreak` to forbid it and `\allowbreak` to mark it as an ordinary allowed break.
An explicit hint overrides the automatic priority for the gap before the following atom.
The same hints affect opt-in display wrapping.

Break priorities do not depend on the paragraph width and are deterministic for the same input, font, preamble, limits and layout version.

## JavaScript

```js
const fragments = engine.inlineFragments(
  'a + b + c + d = e + f + g',
  'tex',
  { display: false },
);
```

The host walks the fragments and maintains one line width.
When the next fragment does not fit, it picks a gap whose `break_before` meets its policy, starts the next line at that fragment and omits the gap width at the line boundary.
If no allowed break exists before the overflow, the host keeps the fragment on the current line or overflows horizontally.

```js
function breakLines(result, maxWidthEm, allowed) {
  const widths = result.fragments.map((fragment) => fragment.width);
  const gapWidths = result.gaps.map((gap) => gap.width);
  const lines = [];
  let start = 0;
  while (start < widths.length) {
    let end = start + 1;
    let width = widths[start];
    while (end < widths.length) {
      const gap = gapWidths[end - 1];
      if (width + gap + widths[end] > maxWidthEm) break;
      width += gap + widths[end];
      end += 1;
    }
    if (end === widths.length) {
      lines.push(result.fragments.slice(start));
      break;
    }
    let next = end;
    for (let candidate = end; candidate > start; candidate -= 1) {
      const gap = result.gaps[candidate - 1];
      if (allowed(gap.break_before)) {
        next = candidate;
        break;
      }
    }
    lines.push(result.fragments.slice(start, next));
    start = next;
  }
  return lines;
}
```

See the live demo at `/demos/inline-fragments/` and `/ru/demos/inline-fragments/`.
The demo runs a small host paragraph engine on top of the returned fragments.

## CLI and native hosts

The CLI command `mathwright fragments` prints the same JSON result, and `--json` wraps it in `agent-response/1`.

```sh
mathwright fragments 'a + b + c + d = e' --json
```

The same operation is available as `inlineFragments` in WASM, Node and OpenHarmony, as `inline_fragments_json` in C++ and the C ABI function `mw_engine_inline_fragments_json`, as `inlineFragments` in JVM and Android, and as `inlineFragments` in Apple Swift.
All hosts reject `wrapWidth` or `wrap_width` on this operation because fragment layout is independent of display wrapping.
