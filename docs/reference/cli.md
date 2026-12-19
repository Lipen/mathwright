# CLI reference

The `mathwright-cli` crate builds the `mathwright` binary.
It provides rendering, golden snapshots, corpus statistics, font inspection and HTML reporting.

The embedded Latin Modern Math font is used when `--font` is omitted and the `bundled-lm-math` feature is enabled.
The feature is enabled by default for CLI builds.

## Global options

| Option | Meaning |
|---|---|
| `-h`, `--help` | Print help for the binary or a subcommand |
| `-V`, `--version` | Print the package version |

## `render`

```text
mathwright render [OPTIONS] <INPUT>
```

`<INPUT>` is a formula in the format selected by `--format`.
The default format is `tex` and TeX input has no `$` delimiters.
Shell quoting protects backslashes and primes.

| Option | Default | Meaning |
|---|---|---|
| `--format <FORMAT>` | `tex` | Input format: `tex`, `ast-json`, `mathml`, `unicodemath` or `auto` |
| `--inspect` | off | Print canonical IR, diagnostics, losses and metrics as JSON without rendering |
| `--font <FONT>` | embedded Latin Modern Math | Path to an OpenType math font |
| `--display` | off | Use display style at the root |
| `--size <SIZE>` | `24` | Font size in pixels per `em`, or points per `em` for PDF |
| `--color <COLOR>` | host default | Named color or `#RGB`, `#RRGGBB`, `#RRGGBBAA` |
| `--svg <SVG>` | none | Write a self-contained SVG file |
| `--png <PNG>` | none | Write an RGBA PNG file through tiny-skia |
| `--pdf <PDF>` | none | Write a path-only vector PDF document |
| `--mathml <MATHML>` | none | Write a MathML Core element |
| `--scene <SCENE>` | none | Write Scene data as `.json` or postcard bytes |
| `--json` | off | Print Scene metrics as JSON instead of SVG |

Named colors accepted by `--color` are `black`, `white`, `red`, `green` and `blue`.
Hex colors accept three, four, six or eight digits, with or without a leading `#`.

When `--color` is omitted, SVG output uses `currentColor` so it inherits the host text color.
When `--color` is given, SVG output embeds the explicit color.
`--size` must be finite and in `(0, 512]`.

Multiple output flags can be combined in one invocation and share a single layout pass.
When no file output flag and no `--json` flag is given, the SVG string is printed to stdout.
`--json` includes the selected format, layout metrics, diagnostics and frontend losses.
`--inspect` includes the `MathIrDocument`, virtual model, font metrics, diagnostics and losses.
Loss entries carry a class such as `approximated_hint` or `dropped_attribute`, a stable code, a message and an optional source span or path.

The `.json` extension selects pretty JSON for `--scene`.
Other extensions write the deterministic postcard wire format with the `MWSC` magic prefix.

## `capabilities`

```text
mathwright capabilities
```

The command prints the CLI host capabilities document as pretty JSON.
It lists schema versions, supported input formats, outputs, operations, features, active limits, thread model and deviations.

## `golden`

```text
mathwright golden [OPTIONS]
```

| Option | Meaning |
|---|---|
| `--update` | Rewrite insta snapshots in place |
| `--hash` | Print the aggregate SHA-256 of postcard Scene serializations |
| `--font <FONT>` | Font used for every formula |
| `--dir <DIR>` | Corpus directory, defaults to `tests/corpus` |

The command checks Scene JSON and SVG snapshots for every top-level `.tex` file in the corpus directory.
`--update` re-executes the CLI with `INSTA_UPDATE=force` to rewrite snapshots.
`--hash` does not inspect snapshots and is used by the cross-platform determinism job.

## `verify-font`

```text
mathwright verify-font [OPTIONS] <FONT>
```

| Option | Meaning |
|---|---|
| `--json` | Emit the report as JSON |
| `--corpus <CORPUS>` | Compare candidate Scenes against a reference font over a corpus directory |
| `--reference <REFERENCE>` | Reference font for `--corpus`, defaults to the embedded Latin Modern Math |

The text report lists glyph count, Unicode code point count, plane-1 style coverage, `MATH` constants and vertical and horizontal stretchy constructions.
With `--corpus`, every top-level formula is laid out with both fonts and compared as postcard bytes.
Any mismatch is printed to stderr and the command exits with code 1.

## `corpus`

```text
mathwright corpus [OPTIONS]
```

| Option | Meaning |
|---|---|
| `--font <FONT>` | Font used for every formula |
| `--dir <DIR>` | Corpus directory, defaults to `tests/corpus` |
| `--parallel` | Lay out formulas in parallel with rayon |

The command lays out top-level formulas and expected-error cases under `<dir>/errors`.
It prints a JSON summary with `formulas`, `expected_errors`, `failed`, `glyph_items`, `rule_items` and `path_items`.
A failed formula or an error case that unexpectedly succeeds causes exit code 1.

## `report`

```text
mathwright report [OPTIONS]
```

| Option | Default | Meaning |
|---|---|---|
| `--font <FONT>` | embedded Latin Modern Math | Font used for every formula |
| `--dir <DIR>` | `tests/corpus` | Corpus directory |
| `--out <OUT>` | `mathwright-report.html` | Output HTML path |
| `--size <SIZE>` | `28` | Scale in pixels per `em` for inline SVG previews |
| `--limit <LIMIT>` | none | Maximum number of formulas included |

The report is a self-contained HTML contact sheet with formula source, inline SVG and metrics.
Failed formulas are shown as error cards and cause exit code 1.

## Corpus file format

Top-level files are `*.tex` files sorted by path.
A file may start with `% inline` or `% display` on its own line to override the default display style.
Leading and trailing whitespace in the TeX source is trimmed.
Error cases live in `<dir>/errors` and are expected to fail layout.

## Error output

Parse, layout, rendering and serialization failures print a single JSON object to stderr.

```json
{
  "error": "parse",
  "code": 2,
  "message": "parse error at 1:5: expected command",
  "offset": 4
}
```

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Success |
| 1 | Formula error, test mismatch, expected error that succeeded or report failure |
| 2 | CLI usage, environment, font path or file I/O error |
